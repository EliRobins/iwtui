use crate::{
    rect::{BorderStyle, Padding, Direction, Rect},
    app::{App, Menu},
    sub,
};

use std::io::{self, Stdout, Write};

use crossterm::{
    style::Color,
    terminal, QueueableCommand,
};

const TITLE_COLOR:       Color = Color::Green;
const HIGHLIGHTED_COLOR: Color = Color::DarkBlue;
const TEXT_COLOR_1:      Color = Color::Rgb { r: 255, g: 255, b: 255 };
const TEXT_COLOR_2:      Color = Color::Rgb { r: 200, g: 200, b: 200 };
const HEADER_COLOR:      Color = Color::Yellow;
const SELECTED_COLOR:    Color = Color::Red;
const HELPER_COLOR:      Color = Color::Yellow;
const HELP_MENU_COLOR:   Color = Color::Yellow;
const BORDER_COLOR:      Color = Color::White;
const DEBUG_COLOR:       Color = Color::Green;

fn draw_networks(stdout: &Stdout, rect: Rect, app: &App) -> io::Result<()> {
    if app.networks.len() == 0 {
        return Ok(());
    }

    rect.highlight_row_between(stdout, app.current_row - app.current_first_row + 2, (5, rect.width - 2), HIGHLIGHTED_COLOR)?;

    for i in 0 .. rect.height - 4 {
        let Some(network) = app.networks.get((app.current_first_row + i) as usize) else {
            break;
        };

        if app.current_first_row + i == app.current_row {
            rect.draw_text(stdout, network, 6, i + 2, Some(TEXT_COLOR_1), Some(HIGHLIGHTED_COLOR))?;
        } else {
            rect.draw_text(stdout, network, 6, i + 2, Some(TEXT_COLOR_2), None)?;
        }
    }
    Ok(())
}

pub fn draw_screen(mut stdout: &Stdout, app: &mut App) -> io::Result<()> {
    let size = terminal::size()?;
    stdout.queue(terminal::Clear(terminal::ClearType::All))?;

    let main_rect = Rect::from_corner_coords((1, 0), (sub!(size.0, 1), sub!(size.1, 2)), Padding::Sides { top: 0, bottom: 0, left: 0, right: 1 }, BorderStyle::Rounded);
    app.num_visible_rows = main_rect.height - 4;
    main_rect.draw_border(stdout, BORDER_COLOR)?;
    main_rect.draw_line(stdout, Direction::Horizontal, 1, BORDER_COLOR)?;
    main_rect.draw_line_between(stdout, Direction::Vertical, 4, (2, sub!(main_rect.height, 2)), BORDER_COLOR)?;
    main_rect.draw_text(stdout, "Available Networks", 7, 0, Some(HEADER_COLOR), None)?;

    let screen = Rect::screen()?;
    screen.draw_centered_text_unbordered(stdout, "iwtui", 0, Some(TITLE_COLOR), None)?;

    if app.connected {
        main_rect.draw_text(stdout, "◖◗", 1, 2, Some(SELECTED_COLOR), None)?;
    }

    draw_networks(stdout, main_rect, app)?;

    let helper_rect = Rect::from_corner_coords((1, sub!(size.1, 1)), (sub!(size.0, 1), sub!(size.1, 1)), Padding::Split(1, 0), BorderStyle::Rounded);
    helper_rect.draw_centered_text_unbordered(stdout, "Help: <?>", 0, Some(HELPER_COLOR), None)?;
    match app.debug {
        Some(ref text) => {
            helper_rect.draw_text_unbordered(stdout, text, 0, 0, Some(DEBUG_COLOR), None)?;
        },
        None => {},
    }

    match &app.current_menu {
        Menu::Networks => {},
        Menu::PasswordPrompt(password_text) => {
            
        },
        Menu::Help => {
            let menu_rect = Rect::from_center(screen.get_center(), 50, 22, Padding::Sides { top: 0, bottom: 0, left: 0, right: 1 }, BorderStyle::Rounded);
            menu_rect.draw_border(stdout, BORDER_COLOR)?;
            menu_rect.fill_unpadded(stdout, None)?;
            menu_rect.draw_centered_text(stdout, "Quit: <Esc> or <q>",         2, Some(HELP_MENU_COLOR), None)?;
            menu_rect.draw_centered_text(stdout, "Scroll up: <Up> or <k>",     5, Some(HELP_MENU_COLOR), None)?;
            menu_rect.draw_centered_text(stdout, "Scroll down: <Down> or <j>", 8, Some(HELP_MENU_COLOR), None)?;
            menu_rect.draw_centered_text(stdout, "Select network: <Enter>",    11, Some(HELP_MENU_COLOR), None)?;
            menu_rect.draw_centered_text(stdout, "Refresh networks: <r>",      14, Some(HELP_MENU_COLOR), None)?;
            menu_rect.draw_centered_text(stdout, "Toggle this menu: <?>",      17, Some(HELP_MENU_COLOR), None)?;
        },
    }

    stdout.flush()?;
    Ok(())
}
