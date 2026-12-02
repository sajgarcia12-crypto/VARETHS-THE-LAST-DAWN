use macroquad::prelude::*;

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

    // Temporary cube platforms for the first movement test.
    draw_rectangle(330.0, floor_y - 92.0, 110.0, 22.0, GRAY);
    draw_rectangle(540.0, floor_y - 165.0, 110.0, 22.0, GRAY);
    draw_rectangle(745.0, floor_y - 105.0, 110.0, 22.0, GRAY);
}
