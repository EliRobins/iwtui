use std::io::{self, Stdout};

use crossterm::{
    style::{SetForegroundColor, Color},
    terminal, cursor, ExecutableCommand,
};

use crate::command_manager::{CommandManager, CommandInput, BlockingState};

pub fn setup_terminal(mut stdout: &Stdout) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;
    Ok(())
}

pub fn setup_styles(mut stdout: &Stdout) -> io::Result<()> {
    stdout.execute(SetForegroundColor(Color::White))?;
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;
    Ok(())
}

pub fn setup_networks(command_manager: &mut CommandManager) {
    command_manager.enqueue_command(CommandInput::GetStations, BlockingState::Blocking);
    command_manager.enqueue_command(CommandInput::GetConnectionState, BlockingState::Blocking);
    command_manager.enqueue_command(CommandInput::GetNetworks, BlockingState::Blocking);
}

pub struct CleanUp {
    debug: String
}

#[allow(dead_code)]
impl CleanUp {
    #[cfg(debug_assertions)]
    pub const DEBUG: bool = true;
    #[cfg(not(debug_assertions))]
    pub const DEBUG: bool = false;

    pub fn new() -> Self {
        Self {
            debug: String::new(),
        }
    }

    pub fn debug(&mut self, msg: String) {
        self.debug = msg + "\n";
    }

    pub fn push_debug(&mut self, msg: &str) {
        self.debug += msg;
        self.debug += "\n";
    }

    pub fn batch_debug(&mut self, msgs: &[String]) {
        for msg in msgs {
            self.debug += msg;
            self.debug += " ";
        }
        self.debug += "\n";
    }
}

impl Drop for CleanUp {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        stdout.execute(cursor::Show).expect("Failed to show cursor.");
        stdout.execute(terminal::LeaveAlternateScreen).expect("Failed to leave alternate screen.");
        terminal::disable_raw_mode().expect("Failed to disable raw mode.");
        if Self::DEBUG { eprint!("{}", self.debug); }
    }
}
