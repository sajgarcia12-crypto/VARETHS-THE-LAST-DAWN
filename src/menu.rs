use macroquad::prelude::*;
use macroquad::file::{load_file, save_file};

const SAVE_PATH: &str = "vareths_save_slots.dat";
const SLOT_COUNT: usize = 5;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Title,
    Slots,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MenuAction {
    None,
    StartGame(usize),
}

pub struct Menu {
    screen: Screen,
    slots: [bool; SLOT_COUNT],
    started_at: f64,
    notice_until: f64,
}

impl Menu {
    pub async fn new() -> Self {
        let mut slots = [false; SLOT_COUNT];
        if let Ok(bytes) = load_file(SAVE_PATH).await {
            let saved = String::from_utf8_lossy(&bytes);
            for (index, value) in saved.trim().split(',').enumerate().take(SLOT_COUNT) {
                slots[index] = value == "1";
            }
        }

        Self {
            screen: Screen::Title,
            slots,
            started_at: get_time(),
            notice_until: 0.0,
        }
    }

    pub async fn update(&mut self) -> MenuAction {
        let Some(pointer) = pointer_pressed() else {
            return MenuAction::None;
        };

        match self.screen {
            Screen::Title => {
                if play_button().contains(pointer) {
                    self.screen = Screen::Slots;
                } else if settings_button().contains(pointer) {
                    self.notice_until = get_time() + 2.2;
                }
            }
            Screen::Slots => {
                if back_button().contains(pointer) {
                    self.screen = Screen::Title;
                    return MenuAction::None;
                }

                for index in 0..SLOT_COUNT {
                    if slot_button(index).contains(pointer) {
                        self.slots[index] = true;
                        let encoded = self.slots.iter()
                            .map(|used| if *used { "1" } else { "0" })
                            .collect::<Vec<_>>()
                            .join(",");
                        let _ = save_file(SAVE_PATH, encoded.as_bytes()).await;
                        return MenuAction::StartGame(index);
                    }
                }
            }
        }

        MenuAction::None
    }

    pub fn draw(&self) {
        draw_sky(self.started_at);

        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::Slots => self.draw_slots(),
        }
    }

    fn draw_title(&self) {
        let w = screen_width();
        let title = "VARETHS";
        let title_size = 76;
        let measured = measure_text(title, None, title_size, 1.0);
        draw_text(
            title,
            (w - measured.width) * 0.5,
            screen_height() * 0.29,
            title_size as f32,
            Color::from_rgba(245, 244, 235, 255),
        );

        let subtitle = "THE LAST DAWN";
        let sub = measure_text(subtitle, None, 25, 1.0);
        draw_text(
            subtitle,
            (w - sub.width) * 0.5,
            screen_height() * 0.29 + 39.0,
            25.0,
            Color::from_rgba(222, 224, 218, 235),
        );

        draw_menu_button(play_button(), "JUGAR", true);
        draw_menu_button(settings_button(), "CONFIGURACION", false);

        if get_time() < self.notice_until {
            draw_centered("PROXIMAMENTE", screen_height() * 0.83, 19.0, WHITE);
        }

        draw_centered("UN MUNDO ESPERA BAJO LA ULTIMA LUZ", screen_height() - 28.0, 14.0,
            Color::from_rgba(220, 226, 232, 190));
    }

    fn draw_slots(&self) {
        draw_centered("SELECCIONA TU PARTIDA", 105.0, 34.0, WHITE);
        draw_centered("CINCO LUGARES PARA CINCO AVENTURAS", 137.0, 16.0,
            Color::from_rgba(220, 226, 232, 220));

        for index in 0..SLOT_COUNT {
            let rect = slot_button(index);
            let fill = if self.slots[index] {
                Color::from_rgba(35, 53, 70, 220)
            } else {
                Color::from_rgba(24, 37, 54, 205)
            };
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0,
                Color::from_rgba(210, 222, 231, 190));

            let label = format!("PARTIDA {}", index + 1);
            draw_text(&label, rect.x + 22.0, rect.y + 34.0, 23.0, WHITE);
            let status = if self.slots[index] { "CONTINUAR" } else { "NUEVA PARTIDA" };
            draw_text(status, rect.x + 22.0, rect.y + 61.0, 15.0,
                Color::from_rgba(205, 218, 228, 220));
        }

        draw_menu_button(back_button(), "VOLVER", false);
    }
}

fn pointer_pressed() -> Option<Vec2> {
    if is_mouse_button_pressed(MouseButton::Left) {
        return Some(mouse_position().into());
    }
    for touch in touches() {
        if touch.phase == TouchPhase::Started {
            return Some(touch.position);
        }
    }
    None
}

fn play_button() -> Rect {
    Rect::new(screen_width() * 0.5 - 112.0, screen_height() * 0.56, 224.0, 54.0)
}

fn settings_button() -> Rect {
    Rect::new(screen_width() * 0.5 - 112.0, screen_height() * 0.56 + 68.0, 224.0, 48.0)
}

fn back_button() -> Rect {
    Rect::new(screen_width() * 0.5 - 95.0, screen_height() - 82.0, 190.0, 48.0)
}

fn slot_button(index: usize) -> Rect {
    let width = 340.0;
    let height = 76.0;
    let gap = 12.0;
    let total = SLOT_COUNT as f32 * height + (SLOT_COUNT as f32 - 1.0) * gap;
    let start_y = (screen_height() - total) * 0.5 + 12.0;
    Rect::new(screen_width() * 0.5 - width * 0.5,
        start_y + index as f32 * (height + gap), width, height)
}

fn draw_menu_button(rect: Rect, label: &str, primary: bool) {
    let fill = if primary {
        Color::from_rgba(205, 215, 218, 235)
    } else {
        Color::from_rgba(22, 37, 55, 205)
    };
    let ink = if primary { Color::from_rgba(26, 39, 52, 255) } else { WHITE };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0,
        Color::from_rgba(230, 237, 240, 220));
    let size = if primary { 24 } else { 18 };
    let text = measure_text(label, None, size, 1.0);
    draw_text(label, rect.x + (rect.w - text.width) * 0.5,
        rect.y + rect.h * 0.5 + text.height * 0.32, size as f32, ink);
}

fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    let measured = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - measured.width) * 0.5, y, size, color);
}

fn draw_sky(started_at: f64) {
    let w = screen_width();
    let h = screen_height();
    let time = (get_time() - started_at) as f32;

    for y in 0..32 {
        let t = y as f32 / 31.0;
        let color = Color::new(
            0.035 + 0.18 * t,
            0.075 + 0.27 * t,
            0.15 + 0.34 * t,
            1.0,
        );
        draw_rectangle(0.0, y as f32 * h / 32.0, w, h / 32.0 + 1.0, color);
    }

    // Heavenly light shafts descending through the clouds.
    for index in 0..7 {
        let x = w * (0.12 + index as f32 * 0.13) + (time * 5.0).sin() * 9.0;
        let alpha = 0.025 + 0.025 * ((time * 0.7 + index as f32).sin() * 0.5 + 0.5);
        let light = Color::new(0.78, 0.86, 0.91, alpha);
        draw_triangle(vec2(x - 34.0, 0.0), vec2(x + 34.0, 0.0),
            vec2(x + 92.0, h * 0.82), light);
    }

    // Soft glowing opening in the clouds.
    let glow_x = w * 0.5 + (time * 0.18).sin() * 18.0;
    for layer in (1..=9).rev() {
        let radius = 34.0 + layer as f32 * 20.0;
        let alpha = 0.012 + (10 - layer) as f32 * 0.004;
        draw_circle(glow_x, h * 0.18, radius,
            Color::new(0.82, 0.89, 0.93, alpha));
    }

    // Slow clouds, built from overlapping soft shapes.
    for index in 0..6 {
        let drift = (time * (5.0 + index as f32) * 0.12).sin() * 22.0;
        let x = (index as f32 * 207.0 + time * (7.0 + index as f32 * 0.7) + drift)
            .rem_euclid(w + 260.0) - 130.0;
        let y = h * (0.13 + (index % 3) as f32 * 0.105);
        let cloud = Color::new(0.68, 0.77, 0.84, 0.13);
        draw_ellipse(x, y, 95.0, 19.0, 0.0, cloud);
        draw_ellipse(x - 34.0, y - 8.0, 43.0, 23.0, 0.0, cloud);
        draw_ellipse(x + 28.0, y - 11.0, 52.0, 27.0, 0.0, cloud);
    }

    // Floating motes of light.
    for index in 0..34 {
        let seed = index as f32 * 17.31;
        let x = (seed * 31.0 + time * (7.0 + (index % 4) as f32 * 2.0))
            .rem_euclid(w);
        let y = (seed * 13.0 - time * (8.0 + (index % 5) as f32 * 2.0))
            .rem_euclid(h);
        let pulse = 0.35 + 0.45 * ((time * 1.4 + seed).sin() * 0.5 + 0.5);
        draw_circle(x, y, 1.0 + (index % 3) as f32 * 0.55,
            Color::new(0.91, 0.94, 0.91, pulse));
    }

    // Dark distant silhouettes frame the title screen.
    draw_triangle(vec2(0.0, h), vec2(0.0, h * 0.78),
        vec2(w * 0.18, h), Color::from_rgba(9, 19, 31, 230));
    draw_triangle(vec2(w, h), vec2(w, h * 0.76),
        vec2(w * 0.80, h), Color::from_rgba(9, 19, 31, 230));
    draw_rectangle(0.0, h - 12.0, w, 12.0, Color::from_rgba(8, 17, 28, 245));
}
