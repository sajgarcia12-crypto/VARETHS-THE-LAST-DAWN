use macroquad::prelude::*;

use crate::{input::Controls, world};

const PLAYER_SIZE: f32 = 34.0;
const MOVE_SPEED: f32 = 260.0;
const GRAVITY: f32 = 1050.0;
const JUMP_SPEED: f32 = 470.0;

pub struct Player {
    position: Vec2,
    velocity: Vec2,
    grounded: bool,
}

impl Player {
    pub fn new() -> Self {
        Self {
            position: vec2(150.0, 360.0),
            velocity: Vec2::ZERO,
            grounded: false,
        }
    }

    pub fn update(&mut self, delta: f32, controls: Controls) {
        let previous_bottom = self.position.y + PLAYER_SIZE;

        self.velocity.x = controls.move_x * MOVE_SPEED;
        self.velocity.y += GRAVITY * delta;

        if controls.jump_pressed && self.grounded {
            self.velocity.y = -JUMP_SPEED;
            self.grounded = false;
        }

        self.position.x += self.velocity.x * delta;
        self.position.y += self.velocity.y * delta;

        let mut landed = false;
        let floor_y = screen_height() - 70.0;

        if self.velocity.y >= 0.0 && self.position.y + PLAYER_SIZE >= floor_y {
            self.position.y = floor_y - PLAYER_SIZE;
            self.velocity.y = 0.0;
            landed = true;
        }

        // One-way platform collision: the player can land on top while falling.
        if self.velocity.y >= 0.0 {
            for platform in world::platforms() {
                let current_bottom = self.position.y + PLAYER_SIZE;
                let overlaps_x = self.position.x + PLAYER_SIZE > platform.x
                    && self.position.x < platform.x + platform.w;
                let crossed_top = previous_bottom <= platform.y
                    && current_bottom >= platform.y;

                if overlaps_x && crossed_top {
                    self.position.y = platform.y - PLAYER_SIZE;
                    self.velocity.y = 0.0;
                    landed = true;
                    break;
                }
            }
        }

        self.grounded = landed;
        self.position.x = self.position.x.clamp(0.0, screen_width() - PLAYER_SIZE);
    }

    pub fn position(&self) -> Vec2 {\n        self.position\n    }\n\n    pub fn set_position(&mut self, position: Vec2) {\n        self.position = vec2(\n            position.x.clamp(0.0, (screen_width() - PLAYER_SIZE).max(0.0)),\n            position.y.clamp(0.0, (screen_height() - PLAYER_SIZE).max(0.0)),\n        );\n        self.velocity = Vec2::ZERO;\n        self.grounded = false;\n    }\n\n    pub fn draw(&self) {
        draw_rectangle(
            self.position.x,
            self.position.y,
            PLAYER_SIZE,
            PLAYER_SIZE,
            Color::from_rgba(220, 225, 235, 255),
        );
        draw_rectangle_lines(
            self.position.x,
            self.position.y,
            PLAYER_SIZE,
            PLAYER_SIZE,
            2.0,
            Color::from_rgba(90, 100, 125, 255),
        );
    }
}
