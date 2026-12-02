use macroquad::prelude::*;

use crate::input::Controls;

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
        self.velocity.x = controls.move_x * MOVE_SPEED;
        self.velocity.y += GRAVITY * delta;

        if controls.jump_pressed && self.grounded {
            self.velocity.y = -JUMP_SPEED;
            self.grounded = false;
        }

        self.position.x += self.velocity.x * delta;
        self.position.y += self.velocity.y * delta;

        let floor_y = screen_height() - 70.0;
        if self.position.y + PLAYER_SIZE > floor_y {
            self.position.y = floor_y - PLAYER_SIZE;
            self.velocity.y = 0.0;
            self.grounded = true;
        }

        self.position.x = self.position.x.clamp(0.0, screen_width() - PLAYER_SIZE);
    }

    pub fn draw(&self) {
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
