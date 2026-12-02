use macroquad::prelude::*;

const PAGE_SECONDS: f32 = 5.4;

pub struct Intro {
    page: usize,
    page_time: f32,
    total_time: f32,
}

impl Intro {
    pub fn new() -> Self {
        Self { page: 0, page_time: 0.0, total_time: 0.0 }
    }

    // Returns true when the player finishes or skips the prologue.
    pub fn update(&mut self, delta: f32) -> bool {
        self.page_time += delta;
        self.total_time += delta;

        if self.page >= 3 {
            return self.page_time >= 1.0;
        }

        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
            return true;
        }

        let pointer = if is_mouse_button_pressed(MouseButton::Left) {
            Some(mouse_position().into())
        } else {
            touches().iter()
                .find(|touch| touch.phase == TouchPhase::Started)
                .map(|touch| touch.position)
        };
        if let Some(pointer) = pointer {
            if skip_button().contains(pointer) {
                return true;
            }
            self.page += 1;
            self.page_time = 0.0;
            if self.page >= 3 {
                self.page_time = 0.0;
            }
        }

        if self.page < 3 && self.page_time >= PAGE_SECONDS {
            self.page += 1;
            self.page_time = 0.0;
        }
        false
    }

    pub fn draw(&self) {
        let w = screen_width();
        let h = screen_height();
        let t = self.total_time;
        let fade = (self.page_time / 1.0).clamp(0.0, 1.0);
        clear_background(Color::from_rgba(8, 12, 21, 255));

        // Distant dawn and drifting light behind the abandoned city.
        for layer in (1..=12).rev() {
            let radius = 26.0 + layer as f32 * 24.0;
            draw_circle(w * 0.72, h * 0.36, radius,
                Color::new(0.72, 0.78, 0.80, 0.008 + (12-layer) as f32 * 0.002));
        }
        draw_circle(w * 0.72 + (t * 0.12).sin() * 8.0, h * 0.36, 42.0,
            Color::from_rgba(202, 211, 207, 105));

        // Broken skyline, towers and distant rooftops.
        let skyline = Color::from_rgba(16, 23, 34, 255);
        draw_rectangle(0.0, h * 0.60, w, h * 0.40, skyline);
        for i in 0..13 {
            let x = i as f32 * (w / 12.0) - 24.0;
            let height = h * (0.12 + ((i * 7 % 5) as f32 * 0.035));
            let width = 42.0 + (i % 3) as f32 * 15.0;
            draw_rectangle(x, h * 0.60 - height, width, height, skyline);
            draw_triangle(vec2(x, h * 0.60 - height),
                vec2(x + width * 0.55, h * 0.60 - height - 17.0),
                vec2(x + width, h * 0.60 - height), skyline);
            if i % 2 == 0 {
                draw_rectangle(x + width * 0.45, h * 0.60 - height + 22.0, 5.0, 16.0,
                    Color::from_rgba(179, 187, 177, 75));
            }
        }

        // Foreground ruins frame the view.
        draw_triangle(vec2(0.0, h), vec2(0.0, h*0.72), vec2(w*0.22, h), Color::from_rgba(7, 11, 18, 255));
        draw_triangle(vec2(w, h), vec2(w, h*0.70), vec2(w*0.77, h), Color::from_rgba(7, 11, 18, 255));

        // The traveller, deliberately a temporary silhouette until original art is ready.
        let hero_x = w * 0.29 + (t * 0.10).sin() * 3.0;
        let ground = h * 0.84;
        draw_ellipse(hero_x, ground - 5.0, 23.0, 7.0, 0.0, Color::from_rgba(0, 0, 0, 120));
        draw_circle(hero_x, ground - 55.0, 12.0, Color::from_rgba(8, 12, 18, 255));
        draw_rectangle(hero_x - 10.0, ground - 47.0, 20.0, 38.0, Color::from_rgba(8, 12, 18, 255));
        draw_triangle(vec2(hero_x - 8.0, ground - 39.0), vec2(hero_x + 9.0, ground - 38.0),
            vec2(hero_x + 17.0, ground - 8.0), Color::from_rgba(8, 12, 18, 255));

        // Cinematic letterbox bars.
        draw_rectangle(0.0, 0.0, w, h * 0.085, BLACK);
        draw_rectangle(0.0, h * 0.92, w, h * 0.08, BLACK);

        let lines = [
            "DESPUES DE UN LARGO VIAJE...",
            "REGRESASTE AL LUGAR QUE LLAMABAS HOGAR.",
            "PERO LA CIUDAD YA NO TE RECONOCE.",
        ];
        let line = lines[self.page.min(2)];
        let measured = measure_text(line, None, 23, 1.0);
        let alpha = (fade * 255.0) as u8;
        draw_text(line, (w - measured.width) * 0.5, h * 0.79, 23.0,
            Color::from_rgba(235, 236, 225, alpha));

        let hint = "TOCA PARA CONTINUAR";
        let hint_size = measure_text(hint, None, 14, 1.0);
        draw_text(hint, (w - hint_size.width) * 0.5, h * 0.89, 14.0,
            Color::from_rgba(190, 199, 204, 190));
        let skip = skip_button();
        draw_rectangle(skip.x, skip.y, skip.w, skip.h, Color::from_rgba(20, 28, 39, 190));
        draw_rectangle_lines(skip.x, skip.y, skip.w, skip.h, 1.0, Color::from_rgba(170, 185, 192, 180));
        draw_text("SALTAR", skip.x + 13.0, skip.y + 23.0, 14.0, WHITE);

        let overlay_alpha = if self.page >= 3 {
            self.page_time.clamp(0.0, 1.0)
        } else if self.total_time < 1.0 {
            1.0 - self.total_time
        } else {
            0.0
        };
        if overlay_alpha > 0.0 {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, overlay_alpha));
        }
    }
}

fn skip_button() -> Rect {
    Rect::new(screen_width() - 112.0, screen_height() - 48.0, 94.0, 30.0)
}
