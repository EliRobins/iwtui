use std::{
    collections::VecDeque,
    fmt,
};

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub enum BlockingState {
    Blocking,
    Nonblocking,
}

use crate::{
    network::{get_stations, get_networks, get_connection_state, connect, disconnect, scan, Result, Error},
    thread_pool::ThreadPool,
    network::ConnectionState,
    setup::CleanUp,
    app::RowData,
};

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
pub enum CommandInput {
    GetStations,
    GetNetworks,
    GetConnectionState,
    Connect(String),
    Disconnect,
    Scan,
}

impl fmt::Display for CommandInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Self::GetStations => "Get stations".to_string(),
            Self::GetNetworks => "Get networks".to_string(),
            Self::GetConnectionState => "Get connection state".to_string(),
            Self::Connect(network) => format!("Connect to {}", network),
            Self::Disconnect => "Disconnect".to_string(),
            Self::Scan => "Scan".to_string(),
        })
    }
}

pub enum CommandOutput {
    GetStations(Vec<String>),
    GetNetworks(Vec<String>),
    GetConnectionState(ConnectionState),
    Connect,
    Disconnect,
    Scan,
}

pub struct CommandManager {
    pub command_queue: VecDeque<(CommandInput, BlockingState)>,
    pub command_pool: ThreadPool<Result<CommandOutput>>,
    pub running_commands: VecDeque<(CommandInput, usize)>,
    pub network_data: NetworkData,
    pub blocked: bool,
}

#[derive(Default)]
pub struct NetworkData {
    pub station: Option<String>,
    pub connection_state: Option<ConnectionState>,
    pub networks: Vec<String>,
}

impl CommandManager {
    const POOLS: usize = 6;

    pub fn new() -> Self {
        Self {
            command_queue: VecDeque::new(),
            command_pool: ThreadPool::new(Self::POOLS),
            running_commands: VecDeque::new(),
            network_data: NetworkData::default(),
            blocked: false,
        }
    }

    pub fn enqueue_command(&mut self, command: CommandInput, blocking_state: BlockingState) {
        self.command_queue.push_back((command, blocking_state));
    }

    pub fn dequeue_command(&mut self) -> Option<usize> {
        let network_data = &mut self.network_data;

        if let Some((command, blocking_state)) = self.command_queue.pop_front() {
            match command {
                CommandInput::GetStations => {
                    self.blocked |= blocking_state == BlockingState::Blocking;
                    let id = get_stations(&mut self.command_pool);
                    if let Some(id) = id {
                        self.running_commands.push_back((command, id));
                    }
                    id
                },
                CommandInput::GetNetworks => {
                    if let (Some(station), Some(connection_state)) = (&network_data.station, network_data.connection_state) {
                        self.blocked |= blocking_state == BlockingState::Blocking;
                        let id = get_networks(station, connection_state, &mut self.command_pool);
                        if let Some(id) = id {
                            self.running_commands.push_back((command, id));
                        }
                        id
                    } else {
                        None
                    }
                },
                CommandInput::GetConnectionState => {
                    if let Some(ref station) = network_data.station {
                        self.blocked |= blocking_state == BlockingState::Blocking;
                        let id = get_connection_state(station, &mut self.command_pool);
                        if let Some(id) = id {
                            self.running_commands.push_back((command, id));
                        }
                        id
                    } else {
                        None
                    }
                },
                CommandInput::Connect(ref network) => {
                    if let Some(ref station) = network_data.station {
                        self.blocked |= blocking_state == BlockingState::Blocking;
                        let id = connect(station, network, &mut self.command_pool);
                        if let Some(id) = id {
                            self.running_commands.push_back((command, id));
                        }
                        id
                    } else {
                        None
                    }
                },
                CommandInput::Disconnect => {
                    if let Some(ref station) = network_data.station {
                        self.blocked |= blocking_state == BlockingState::Blocking;
                        let id = disconnect(station, &mut self.command_pool);
                        if let Some(id) = id {
                            self.running_commands.push_back((command, id));
                        }
                        id
                    } else {
                        None
                    }
                },
                CommandInput::Scan => {
                    if let Some(ref station) = network_data.station {
                        self.blocked |= blocking_state == BlockingState::Blocking;
                        let id = scan(station, &mut self.command_pool);
                        if let Some(id) = id {
                            self.running_commands.push_back((command, id));
                        }
                        id
                    } else {
                        None
                    }
                },
            }
        } else {
            None
        }
    }

    pub fn dequeue_nonblocking_commands(&mut self) -> Vec<Option<usize>> {
        let mut ids = Vec::new();

        while let Some((_, BlockingState::Nonblocking)) = self.command_queue.front() {
            ids.push(self.dequeue_command());
        }

        ids
    }

    pub fn get_finished_outputs(&mut self, app_debug: &mut Option<String>, clean_up: &mut CleanUp) -> Result<Vec<CommandOutput>> {
        let mut finished_outputs: Vec<CommandOutput> = Vec::new();
        let command_pool = &mut self.command_pool;
        let mut finished_count = 0;

        for i in 0..command_pool.capacity {
            if let Some(ref thread)= command_pool.threads[i] && thread.is_finished() {
                finished_outputs.push(command_pool.join(i).map_err(|_| Error::Thread)?.expect("thread that exists and is finished actually doesn't exist")?);
                finished_count += 1;
            }
        }

        const DEBUG_FINISHED_OUTPUTS: bool = false;
        if DEBUG_FINISHED_OUTPUTS && CleanUp::DEBUG && finished_count != 0 {
            let msg = format!("{}GOT_OUTPUTS: {}", if self.blocked { "(blocked) " } else { "" }, finished_count);
            clean_up.push_debug(&msg);
            debug(app_debug, msg);
        }

        Ok(finished_outputs)
    }

    pub fn handle_finished_threads(&mut self, row_data: &mut RowData, thread_rows: &mut RowData, app_debug: &mut Option<String>, clean_up: &mut CleanUp) -> Result<bool> {
        let mut draw_screen = false;
        let finished_thread_values = self.get_finished_outputs(app_debug, clean_up)?;
        let blocked_prefix = if self.blocked { "(blocked) " } else { "" };

        if !self.blocked {
            self.dequeue_nonblocking_commands();
            // If there are no other running commands, now we can dequeue a blocking command
            if self.command_pool.length == 0 {
                self.dequeue_command();
            }
        }

        let mut i = 0;
        while i < self.running_commands.len() {
            let (_, id) = self.running_commands[i];
            if self.command_pool.threads[id].is_none() {
                if thread_rows.current_row >= i as u16 {
                    thread_rows.current_row = thread_rows.current_row.saturating_sub(1);
                }
                self.running_commands.remove(i);
            } else {
                i += 1;
            }
        }

        for value in finished_thread_values {
            self.blocked = false;
            match value {
                CommandOutput::GetStations(stations) => {
                    if CleanUp::DEBUG {
                        let mut msgs: Vec<String> = Vec::new();
                        msgs.push(format!("{}Get Stations:", blocked_prefix));
                        for station in &stations {
                            msgs.push(station.to_string());
                        }
                        clean_up.batch_debug(&msgs);
                        batch_debug(app_debug, &msgs);
                    }

                    self.network_data.station = stations.into_iter().next();
                },
                CommandOutput::GetNetworks(networks) => {
                    if CleanUp::DEBUG {
                        let mut msgs: Vec<String> = Vec::new();
                        msgs.push(format!("{}Get Networks:", blocked_prefix));
                        for network in &networks {
                            msgs.push(network.to_string());
                        }
                        clean_up.batch_debug(&msgs);
                        batch_debug(app_debug, &msgs);
                    }

                    if !networks.is_empty() && row_data.current_row >= networks.len() as u16 {
                        row_data.current_row = (networks.len() as u16).saturating_sub(1);
                        row_data.current_first_row = u16::min(row_data.current_row, row_data.current_first_row);
                    }

                    self.network_data.networks = networks;
                    draw_screen = true;
                },
                CommandOutput::GetConnectionState(connection_state) => {
                    if CleanUp::DEBUG {
                        let msg = format!("{}Get Connection State: {}", blocked_prefix, connection_state);
                        clean_up.push_debug(&msg);
                        debug(app_debug, msg);
                    }

                    self.network_data.connection_state = Some(connection_state);
                    draw_screen = true;
                },
                CommandOutput::Connect => {
                    if CleanUp::DEBUG {
                        let msg = format!("{}Connect", blocked_prefix);
                        clean_up.push_debug(&msg);
                        debug(app_debug, msg);
                    }

                    // change the rows so that the highlighted network is consistent
                    row_data.current_row = 0;
                    row_data.current_first_row = 0;

                    self.network_data.connection_state = Some(ConnectionState::Connected);
                    self.enqueue_command(CommandInput::GetNetworks, BlockingState::Nonblocking);
                    draw_screen = true;
                },
                CommandOutput::Disconnect => {
                    if CleanUp::DEBUG {
                        let msg = format!("{}Disconnect", blocked_prefix);
                        clean_up.push_debug(&msg);
                        debug(app_debug, msg);
                    }

                    self.network_data.connection_state = Some(ConnectionState::Disconnected);
                    self.enqueue_command(CommandInput::GetNetworks, BlockingState::Nonblocking);
                    draw_screen = true;
                },
                CommandOutput::Scan => {
                    if CleanUp::DEBUG {
                        let msg = format!("{}Scan", blocked_prefix);
                        clean_up.push_debug(&msg);
                        debug(app_debug, msg);
                    }
                },
            };
        };

        Ok(draw_screen)
    }

    pub fn get_thread_summary(&self) -> Vec<String> {
        self.running_commands.iter().map(|(command, _)| command.to_string()).collect()
    }
}

fn debug(app_debug: &mut Option<String>, msg: String) {
    *app_debug = Some(msg);
}

fn batch_debug(app_debug: &mut Option<String>, msgs: &[String]) {
    *app_debug = Some(String::new());
    for msg in msgs {
        if let Some(ref mut debug) = *app_debug {
            *debug += msg;
            *debug += " ";
        }
    }
}
