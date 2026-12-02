use macroquad::prelude::*;

pub fn platforms() -> [Rect; 3] {
    let floor_y = screen_height() - 70.0;
    [
        Rect::new(330.0, floor_y - 92.0, 110.0, 22.0),
        Rect::new(540.0, floor_y - 165.0, 110.0, 22.0),
        Rect::new(745.0, floor_y - 105.0, 110.0, 22.0),
    ]
}

pub fn draw_world() {
    let floor_y = screen_height() - 70.0;

    draw_rectangle(
        0.0,
        floor_y,
        screen_width(),
        70.0,
        Color::from_rgba(65, 72, 88, 255),
    );
    draw_rectangle(
        0.0,
        floor_y,
        screen_width(),
        5.0,
        Color::from_rgba(135, 148, 170, 255),
    );

    for platform in platforms() {
        draw_rectangle(platform.x, platform.y, platform.w, platform.h, GRAY);
    }
}
