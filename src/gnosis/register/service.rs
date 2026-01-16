use crate::gnosis::cli::{ArgMatches, Command};
use miette::Result;

use super::types::{CommandRegistration, CommandRegistry};


impl CommandRegistry {
    pub fn new() -> Self {
        let mut commands = Vec::new();
        
        
        for registration in inventory::iter::<CommandRegistration> {
            let cmd_instance = (registration.factory)();
            commands.push(cmd_instance);
        }
        
        
        commands.sort_by_key(|c| c.name());

        Self { commands }
    }

    pub fn build_cli(&self, root: Command) -> Command {
        let mut app = root;
        for cmd in &self.commands {
            let sub = cmd.register(Command::new(cmd.name()));
            app = app.subcommand(sub);
        }
        app
    }

    pub fn dispatch(&self, matches: &ArgMatches) -> Result<()> {
        let (sub_name, sub_matches) = match matches.subcommand() {
            Some(x) => x,
            None => return Ok(()),
        };

        for cmd in &self.commands {
            if cmd.name() == sub_name {
                return cmd.execute(sub_matches);
            }
        }
        
        miette::bail!("Unknown command: {}", sub_name)
    }
}


impl Default for CommandRegistry {
    fn default() -> Self {
        Self::new()
    }
}
