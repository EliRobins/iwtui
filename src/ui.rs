use crate::rect::{BorderStyle, Padding, Direction, Rect};

use std::io::{self, Stdout, Write};

use crossterm::{
    style::Color,
    terminal, QueueableCommand,
};

pub fn draw_screen(mut stdout: &Stdout, state: &bool) -> io::Result<()> {
    stdout.queue(terminal::Clear(terminal::ClearType::All))?;

    if *state {
        let plain_rect = Rect::new(1, 1, 12, 4, Padding::Split(1, 0), BorderStyle::Plain);
        plain_rect.draw_border(stdout)?;
        plain_rect.draw_text(stdout, "Hello, world!", 0, 0, Some(Color::Rgb { r: 255, g: 255, b: 255}), None)?;

        let rounded_rect = Rect::new(13, 1, 20, 7, Padding::Split(1, 0), BorderStyle::Rounded);
        rounded_rect.highlight_row(stdout, 0, Color::Blue)?;
        rounded_rect.draw_text(stdout, "Hello, world!", 0, 0, Some(Color::Rgb { r: 255, g: 255, b: 255}), Some(Color::Blue))?;
        rounded_rect.draw_border(stdout)?;

        let side_rect = Rect::new(50, 1, 40, 20, Padding::Split(1, 0), BorderStyle::Rounded);
        side_rect.draw_border(stdout)?;
        side_rect.draw_line(stdout, Direction::Vertical, 2)?;
        side_rect.draw_line(stdout, Direction::Horizontal, 2)?;
        side_rect.draw_intersection(stdout, 3, 2)?;
    }

    stdout.flush()?;

    Ok(())
}
