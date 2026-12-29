use crossterm::event::KeyCode;

use crate::command_manager::CommandManager;

pub fn process_keypress(key_code: KeyCode, app: &mut App) -> bool {
    use crate::{
        network::ConnectionState,
        command_manager::{CommandInput, BlockingState},
        setup::setup_networks,
    };

    let mut should_quit = false;
    let row_data = &mut app.row_data;
    let thread_rows = &mut app.thread_rows;
    let network_data = &mut app.command_manager.network_data;

    match app.current_menu {
        Menu::Networks => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc => should_quit = true,
                KeyCode::Char('k') | KeyCode::Up => {
                    if row_data.current_row > u16::MIN {
                        if row_data.current_first_row == row_data.current_row {
                            row_data.current_first_row -= 1;
                        }
                        row_data.current_row -= 1;
                    }
                },
                KeyCode::Char('j') | KeyCode::Down => {
                    if row_data.current_row < u16::MAX && row_data.current_row < (network_data.networks.len() as u16).saturating_sub(1) {
                        if row_data.current_first_row + row_data.num_visible_rows == row_data.current_row + 1 {
                            row_data.current_first_row += 1;
                        }
                        row_data.current_row += 1;
                    }
                },
                KeyCode::Enter => {
                    if let Some(connection_state) = network_data.connection_state && !network_data.networks.is_empty() {
                        if connection_state != ConnectionState::Connected || row_data.current_row != 0 { // checking if we're already connected to the highlighted network
                            let network = network_data.networks[row_data.current_row as usize].clone();
                            app.command_manager.enqueue_command(CommandInput::Connect(network), BlockingState::Nonblocking);
                        } else {
                            app.command_manager.enqueue_command(CommandInput::Disconnect, BlockingState::Nonblocking);
                        }
                    }
                },
                KeyCode::Char('r') => {
                    setup_networks(&mut app.command_manager)
                },
                KeyCode::Char('s') => {
                    app.command_manager.enqueue_command(CommandInput::Scan, BlockingState::Nonblocking);
                },
                KeyCode::Char('?') => {
                    app.current_menu = Menu::Help;
                },
                KeyCode::Char('o') => {
                    app.current_menu = Menu::ThreadManager;
                },
                KeyCode::Char('d') => {
                    app.current_menu = Menu::PasswordPrompt(String::new());
                }
                _ => {},
            }
        },

        Menu::Help => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc | KeyCode::Char('?') => {
                    app.current_menu = Menu::Networks;
                }
                _ => {},
            }
        },

        Menu::ThreadManager => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc | KeyCode::Char('o') => {
                    app.current_menu = Menu::Networks;
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if thread_rows.current_row > u16::MIN {
                        if thread_rows.current_first_row == thread_rows.current_row {
                            thread_rows.current_first_row -= 1;
                        }
                        thread_rows.current_row -= 1;
                    }
                },
                KeyCode::Char('j') | KeyCode::Down => {
                    if thread_rows.current_row < u16::MAX && thread_rows.current_row < (app.command_manager.get_thread_summary().len() as u16).saturating_sub(1) {
                        if thread_rows.current_first_row + thread_rows.num_visible_rows == thread_rows.current_row + 1 {
                            thread_rows.current_first_row += 1;
                        }
                        thread_rows.current_row += 1;
                    }
                },
                KeyCode::Char('r') => {
                    setup_networks(&mut app.command_manager)
                },
                _ => {},
            }
            
        },

        Menu::PasswordPrompt(ref mut password_text) => {
            match key_code {
                KeyCode::Esc => {
                    app.current_menu = Menu::Networks;
                },
                KeyCode::Char(char) => {
                    password_text.push(char);
                    app.debug = Some(password_text.clone());
                },
                KeyCode::Backspace => {
                    password_text.pop();
                    app.debug = Some(password_text.clone());
                }
                KeyCode::Enter => {
                    todo!("Implement password entering");
                }
                _ => {},
            }
        },
    };

    should_quit
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Menu {
    Networks,
    Help,
    ThreadManager,
    PasswordPrompt(String),
}


#[derive(Default)]
pub struct RowData {
    pub current_row: u16,
    pub current_first_row: u16,
    pub num_visible_rows: u16,
}

pub struct App {
    pub debug: Option<String>,
    pub current_menu: Menu,
    pub row_data: RowData, // can only meaningfully be used when self.command_manager.network_data.networks has some elements
    pub thread_rows: RowData,
    pub command_manager: CommandManager,
}

impl App {
    pub fn new() -> Self {
        Self {
            debug: None,
            current_menu: Menu::Networks,
            row_data: RowData::default(),
            thread_rows: RowData::default(),
            command_manager: CommandManager::new(),
        }
    }
}
