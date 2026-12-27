use std::io::{self, Stdout};

use crossterm::{
    style::{self, Color, Stylize},
    terminal, cursor, QueueableCommand,
};

#[allow(dead_code)]
pub enum BorderStyle {
    Plain,
    Rounded,
}

#[allow(dead_code)]
pub enum Padding {
    All(u16),
    Split(u16, u16),
    Sides {
        top: u16,
        bottom: u16,
        left: u16,
        right: u16,
    },
}

#[allow(dead_code)]
pub enum Direction {
    Horizontal,
    Vertical,
}

pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub padding: Padding,
    pub style: BorderStyle,
}

#[allow(dead_code)]
impl Rect {
    pub fn new(x: u16, y: u16, width: u16, height: u16, padding: Padding, style: BorderStyle) -> Self {
        Self { x, y, width, height, padding, style }
    }

    pub fn from_corner_coords(top_left: (u16, u16), bottom_right: (u16, u16), padding: Padding, style: BorderStyle) -> Self {
        Self::new(top_left.0, top_left.1, bottom_right.0 - top_left.0 + 1, bottom_right.1 - top_left.1 + 1, padding, style)
    }

    pub fn from_center(center: (u16, u16), width: u16, height: u16, padding: Padding, style: BorderStyle) -> Self {
        Self::new(center.0.saturating_sub(width / 2), center.1.saturating_sub(height / 2), width, height, padding, style)
    }

    pub fn screen() -> io::Result<Self> {
        let size = terminal::size()?;
        Ok(Self::new(0, 0, size.0, size.1, Padding::All(0), BorderStyle::Plain))
    }

    pub fn get_center(&self) -> (u16, u16) {
        (self.x + self.width.saturating_sub(1) / 2, self.y + self.height.saturating_sub(1) / 2)
    }

    fn screen_bounded_move(mut stdout: &Stdout, size: &(u16, u16), x: u16, y: u16) -> io::Result<bool> {
        if x < size.0 && y < size.1 {
            stdout.queue(cursor::MoveTo(x, y))?;
            return Ok(true);
        }
        Ok(false)
    }

    fn bounded_move(&self, mut stdout: &Stdout, size: &(u16, u16), x: u16, y: u16) -> io::Result<bool> {
        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        let on_screen = x > 0 && x < size.0 && y > 0 && y < size.1;
        let inside_rect = match self.padding {
            Padding::All(p) => x > self.x + p && x < self.x + corrected_width - p && y > self.y + p && y < self.y + corrected_height - p,
            Padding::Split(px, py) => x > self.x + px && x < self.x + corrected_width - px && y > self.y + py && y < self.y + corrected_height - py,
            Padding::Sides {top: pt, bottom: pb, left: pl, right: pr} => x > self.x + pl && x < self.x + corrected_width - pr && y > self.y + pt && y < self.y + corrected_height - pb,
        };

        if on_screen && inside_rect {
            stdout.queue(cursor::MoveTo(x, y))?;
            return Ok(true);
        }
        Ok(false)
    }

    fn bounded_move_unpadded(&self, mut stdout: &Stdout, size: &(u16, u16), x: u16, y: u16) -> io::Result<bool> {
        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        let on_screen = x > 0 && x < size.0 && y > 0 && y < size.1;
        let inside_rect = x > self.x && x < self.x + corrected_width && y > self.y && y < self.y + corrected_height;

        if on_screen && inside_rect {
            stdout.queue(cursor::MoveTo(x, y))?;
            return Ok(true);
        }
        Ok(false)
    }

    fn bounded_move_unbordered(&self, mut stdout: &Stdout, size: &(u16, u16), x: u16, y: u16) -> io::Result<bool> {
        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        let on_screen = x < size.0 && y < size.1;
        let inside_rect = x >= self.x && x <= self.x + corrected_width && y >= self.y && y <= self.y + corrected_height;

        if on_screen && inside_rect {
            stdout.queue(cursor::MoveTo(x, y))?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn draw_line(&self, mut stdout: &Stdout, direction: Direction, relative_coord: u16, color: Color) -> io::Result<()> {
        let size = terminal::size()?;
        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        match direction {
            Direction::Horizontal => {
                if self.bounded_move_unbordered(stdout, &size, self.x, self.y + relative_coord + 1)? {
                    stdout.queue(style::Print("├".with(color)))?;
                }

                for x in self.x + 1 .. self.x + corrected_width {
                    if self.bounded_move_unbordered(stdout, &size, x, self.y + relative_coord + 1)? {
                        stdout.queue(style::Print("─".with(color)))?;
                    }
                }

                if self.bounded_move_unbordered(stdout, &size, self.x + corrected_width, self.y + relative_coord + 1)? {
                    stdout.queue(style::Print("┤".with(color)))?;
                }
            },
            Direction::Vertical => {
                if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, self.y)? {
                    stdout.queue(style::Print("┬".with(color)))?;
                }

                for y in self.y + 1 .. self.y + corrected_height {
                    if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, y)? {
                        stdout.queue(style::Print("│".with(color)))?;
                    }
                }

                if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, self.y + corrected_height)? {
                    stdout.queue(style::Print("┴".with(color)))?;
                }
            },
        }

        Ok(())
    }

    pub fn draw_line_between(&self, mut stdout: &Stdout, direction: Direction, relative_coord: u16, relative_bounds: (u16, u16), color: Color) -> io::Result<()> {
        let size = terminal::size()?;

        match direction {
            Direction::Horizontal => {
                if self.bounded_move_unbordered(stdout, &size, self.x + relative_bounds.0, self.y + relative_coord + 1)? {
                    stdout.queue(style::Print("├".with(color)))?;
                }

                for x in self.x + relative_bounds.0 + 1 .. self.x + relative_bounds.1 + 1 {
                    if self.bounded_move_unbordered(stdout, &size, x, self.y + relative_coord + 1)? {
                        stdout.queue(style::Print("─".with(color)))?;
                    }
                }

                if self.bounded_move_unbordered(stdout, &size, self.x + relative_bounds.1 + 1, self.y + relative_coord + 1)? {
                    stdout.queue(style::Print("┤".with(color)))?;
                }
            },
            Direction::Vertical => {
                if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, self.y + relative_bounds.0)? {
                    stdout.queue(style::Print("┬".with(color)))?;
                }

                for y in self.y + relative_bounds.0 + 1 .. self.y + relative_bounds.1 + 1 {
                    if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, y)? {
                        stdout.queue(style::Print("│".with(color)))?;
                    }
                }

                if self.bounded_move_unbordered(stdout, &size, self.x + relative_coord + 1, self.y + relative_bounds.1 + 1)? {
                    stdout.queue(style::Print("┴".with(color)))?;
                }
            },
        }

        Ok(())
    }

    pub fn draw_intersection(&self, mut stdout: &Stdout, relative_x: u16, relative_y: u16, color: Color) -> io::Result<()> {
        let size = terminal::size()?;

        if self.bounded_move_unpadded(stdout, &size, self.x + relative_x + 1, self.y + relative_y + 1)? {
            stdout.queue(style::Print("┼".with(color)))?;
        };

        Ok(())
    }

    pub fn fill_unpadded(&self, mut stdout: &Stdout, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;
        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        for x in self.x + 1 .. self.x + corrected_width {
            for y in self.y + 1 .. self.y + corrected_height {
                if self.bounded_move_unpadded(stdout, &size, x, y)? {
                    match bg {
                        Some(bg) => {
                            stdout.queue(style::Print(" ".on(bg)))?;
                        },
                        None => {
                            stdout.queue(style::Print(" "))?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    pub fn fill_unbordered(&self, mut stdout: &Stdout, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        for x in self.x .. self.x + self.width {
            for y in self.y .. self.y + self.height {
                if self.bounded_move_unbordered(stdout, &size, x, y)? {
                    match bg {
                        Some(bg) => {
                            stdout.queue(style::Print(" ".on(bg)))?;
                        },
                        None => {
                            stdout.queue(style::Print(" "))?;
                        }
                    }
                }
            }
        }

        Ok(())
    }

    pub fn highlight_row(&self, mut stdout: &Stdout, relative_row: u16, bg: Color) -> io::Result<()> {
        let size = terminal::size()?;
        let corrected_width = self.width.saturating_sub(1);

        let y = self.y + relative_row + 1;
        let starting_x = self.x + 1;
        let ending_x = self.x + corrected_width;

        for x in starting_x..ending_x {
            if self.bounded_move_unpadded(stdout, &size, x, y)? {
                stdout.queue(style::Print(" ".on(bg)))?;
            };
        }

        Ok(())
    }

    pub fn highlight_row_padded(&self, mut stdout: &Stdout, relative_row: u16, bg: Color) -> io::Result<()> {
        let size = terminal::size()?;
        let corrected_width = self.width.saturating_sub(1);

        let y = self.y + relative_row + 1 + match self.padding {
            Padding::All(p) => p,
            Padding::Split(_, py) => py,
            Padding::Sides { top: pt, bottom: _, left: _, right: _ } => pt,
        };

        let starting_x = self.x + 1 + match self.padding {
            Padding::All(p) => p,
            Padding::Split(px, _) => px,
            Padding::Sides { top: _, bottom: _, left: pl, right: _ } => pl,
        };

        let ending_x = self.x + corrected_width + match self.padding {
            Padding::All(p) => p,
            Padding::Split(px, _) => px,
            Padding::Sides { top: _, bottom: _, left: _, right: pr } => pr,
        };

        for x in starting_x..ending_x {
            if self.bounded_move(stdout, &size, x, y)? {
                stdout.queue(style::Print(" ".on(bg)))?;
            };
        }

        Ok(())
    }

    pub fn highlight_row_between(&self, mut stdout: &Stdout, relative_row: u16, cols: (u16, u16), bg: Color) -> io::Result<()> {
        let size = terminal::size()?;

        let y = self.y + relative_row + 1;
        let starting_x = self.x + cols.0 + 1;
        let ending_x = self.x + cols.1 + 1;

        for x in starting_x..ending_x {
            if self.bounded_move_unpadded(stdout, &size, x, y)? {
                stdout.queue(style::Print(" ".on(bg)))?;
            };
        }

        Ok(())
    }

    pub fn highlight_row_padded_between(&self, mut stdout: &Stdout, relative_row: u16, cols: (u16, u16), bg: Color) -> io::Result<()> {
        let size = terminal::size()?;

        let y = self.y + relative_row + 1 + match self.padding {
            Padding::All(p) => p,
            Padding::Split(_, py) => py,
            Padding::Sides { top: pt, bottom: _, left: _, right: _ } => pt,
        };

        let starting_x = self.x + cols.0 + 1 + match self.padding {
            Padding::All(p) => p,
            Padding::Split(px, _) => px,
            Padding::Sides { top: _, bottom: _, left: pl, right: _ } => pl,
        };

        let ending_x = self.x + cols.1 + 1 + match self.padding {
            Padding::All(p) => p,
            Padding::Split(px, _) => px,
            Padding::Sides { top: _, bottom: _, left: _, right: pr } => pr,
        };

        for x in starting_x..ending_x {
            if self.bounded_move(stdout, &size, x, y)? {
                stdout.queue(style::Print(" ".on(bg)))?;
            };
        }

        Ok(())
    }

    pub fn draw_text(&self, mut stdout: &Stdout, text: &str, relative_x: u16, relative_y: u16, fg: Option<Color>, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let chars: Vec<char> = text.chars().collect();

        let (unpadded_x, unpadded_y) = (self.x + relative_x + 1, self.y + relative_y + 1);
        let (padded_x, padded_y) = match self.padding {
            Padding::All(p) => (unpadded_x + p, unpadded_y + p),
            Padding::Split(px, py) => (unpadded_x + px, unpadded_y + py),
            Padding::Sides { top: pt, bottom: _, left: pl, right: _ } => (unpadded_x + pl, unpadded_y + pt),
        };

        for i in 0..self.width {
            if let Some(char) = chars.get(i as usize) {
                if self.bounded_move(stdout, &size, padded_x + i, padded_y)? {
                    match fg {
                        Some(fg) => match bg {
                            Some(bg) => stdout.queue(style::Print(char.with(fg).on(bg)))?,
                            None => stdout.queue(style::Print(char.with(fg)))?,
                        },
                        None => match bg {
                            Some(bg) => stdout.queue(style::Print(char.on(bg)))?,
                            None => stdout.queue(style::Print(char))?,
                        }
                    };
                }
            } else {
                break;
            }
        }


        Ok(())
    }

    pub fn draw_text_unpadded(&self, mut stdout: &Stdout, text: &str, relative_x: u16, relative_y: u16, fg: Option<Color>, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let chars: Vec<char> = text.chars().collect();

        let (x, y) = (self.x + relative_x + 1, self.y + relative_y + 1);

        for i in 0..self.width {
            if let Some(char) = chars.get(i as usize) {
                if self.bounded_move_unpadded(stdout, &size, x + i, y)? {
                    match fg {
                        Some(fg) => match bg {
                            Some(bg) => stdout.queue(style::Print(char.with(fg).on(bg)))?,
                            None => stdout.queue(style::Print(char.with(fg)))?,
                        },
                        None => match bg {
                            Some(bg) => stdout.queue(style::Print(char.on(bg)))?,
                            None => stdout.queue(style::Print(char))?,
                        }
                    };
                }
            } else {
                break;
            }
        }

        Ok(())
    }

    pub fn draw_text_unbordered(&self, mut stdout: &Stdout, text: &str, relative_x: u16, relative_y: u16, fg: Option<Color>, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let chars: Vec<char> = text.chars().collect();

        let (x, y) = (self.x + relative_x, self.y + relative_y);

        for i in 0..self.width {
            if let Some(char) = chars.get(i as usize) {
                if self.bounded_move_unbordered(stdout, &size, x + i, y)? {
                    match fg {
                        Some(fg) => match bg {
                            Some(bg) => stdout.queue(style::Print(char.with(fg).on(bg)))?,
                            None => stdout.queue(style::Print(char.with(fg)))?,
                        },
                        None => match bg {
                            Some(bg) => stdout.queue(style::Print(char.on(bg)))?,
                            None => stdout.queue(style::Print(char))?,
                        }
                    };
                }
            } else {
                break;
            }
        }

        Ok(())
    }

    pub fn draw_centered_text(&self, mut stdout: &Stdout, text: &str, relative_y: u16, fg: Option<Color>, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let chars: Vec<char> = text.chars().collect();
        let length = chars.len() as u16;

        let (x, y) = (self.x + self.width.saturating_sub(length) / 2, self.y + relative_y + 1);

        for i in 0..self.width {
            if let Some(char) = chars.get(i as usize) {
                if self.bounded_move(stdout, &size, x + i, y)? {
                    match fg {
                        Some(fg) => match bg {
                            Some(bg) => stdout.queue(style::Print(char.with(fg).on(bg)))?,
                            None => stdout.queue(style::Print(char.with(fg)))?,
                        },
                        None => match bg {
                            Some(bg) => stdout.queue(style::Print(char.on(bg)))?,
                            None => stdout.queue(style::Print(char))?,
                        }
                    };
                }
            } else {
                break;
            }
        }

        Ok(())
    }

    pub fn draw_centered_text_unbordered(&self, mut stdout: &Stdout, text: &str, relative_y: u16, fg: Option<Color>, bg: Option<Color>) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let chars: Vec<char> = text.chars().collect();
        let length = chars.len() as u16;

        let (x, y) = (self.x + u16::checked_sub(self.width, length).unwrap_or(0) / 2, self.y + relative_y);

        for i in 0..self.width {
            if let Some(char) = chars.get(i as usize) {
                if self.bounded_move_unbordered(stdout, &size, x + i, y)? {
                    match fg {
                        Some(fg) => match bg {
                            Some(bg) => stdout.queue(style::Print(char.with(fg).on(bg)))?,
                            None => stdout.queue(style::Print(char.with(fg)))?,
                        },
                        None => match bg {
                            Some(bg) => stdout.queue(style::Print(char.on(bg)))?,
                            None => stdout.queue(style::Print(char))?,
                        }
                    };
                }
            } else {
                break;
            }
        }

        Ok(())
    }

    pub fn draw_border(&self, mut stdout: &Stdout, color: Color) -> io::Result<()> {
        let size = terminal::size()?;

        if self.x >= size.0 || self.y >= size.1 {
            return Ok(());
        }

        let (corrected_width, corrected_height) = (self.width.saturating_sub(1), self.height.saturating_sub(1));

        if Self::screen_bounded_move(stdout, &size, self.x, self.y)? {
            match self.style {
                BorderStyle::Plain => stdout.queue(style::Print("┌".with(color)))?,
                BorderStyle::Rounded => stdout.queue(style::Print("╭".with(color)))?,
            };
        }

        // draw top
        for offset_x in 1..corrected_width {
            if !Self::screen_bounded_move(stdout, &size, self.x + offset_x, self.y)? {
                break;
            } else {
                stdout.queue(style::Print("─".with(color)))?;
            }
        }

        if Self::screen_bounded_move(stdout, &size, self.x + corrected_width, self.y)? {
            match self.style {
                BorderStyle::Plain => stdout.queue(style::Print("┐".with(color)))?,
                BorderStyle::Rounded => stdout.queue(style::Print("╮".with(color)))?,
            };
        }

        if Self::screen_bounded_move(stdout, &size, self.x, self.y + corrected_height)? {
            match self.style {
                BorderStyle::Plain => stdout.queue(style::Print("└".with(color)))?,
                BorderStyle::Rounded => stdout.queue(style::Print("╰".with(color)))?,
            };
        }

        // draw bottom
        for offset_x in 1..corrected_width {
            if !Self::screen_bounded_move(stdout, &size, self.x + offset_x, self.y + corrected_height)? {
                break;
            }
            stdout.queue(style::Print("─".with(color)))?;
        }

        if Self::screen_bounded_move(stdout, &size, self.x + corrected_width, self.y + corrected_height)? {
            match self.style {
                BorderStyle::Plain => stdout.queue(style::Print("┘".with(color)))?,
                BorderStyle::Rounded => stdout.queue(style::Print("╯".with(color)))?,
            };

        }

        // draw left
        for offset_y in 1..corrected_height {
            if !Self::screen_bounded_move(stdout, &size, self.x, self.y + offset_y)? {
                break;
            }
            stdout.queue(style::Print("│".with(color)))?;
        }

        // draw right
        for offset_y in 1..corrected_height {
            if !Self::screen_bounded_move(stdout, &size, self.x + corrected_width, self.y + offset_y)? {
                break;
            }
            stdout.queue(style::Print("│".with(color)))?;
        }

        Ok(())
    }
}
