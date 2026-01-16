use crate::gnosis::cli::{Command, ArgMatches};
use miette::Result;


pub trait GnosisCommand: Send + Sync {
    fn name(&self) -> &'static str;
    fn register(&self, cmd: Command) -> Command;
    fn execute(&self, args: &ArgMatches) -> Result<()>;
}


pub struct CommandRegistration {
    
    pub factory: fn() -> Box<dyn GnosisCommand>,
}



inventory::collect!(CommandRegistration);

pub struct CommandRegistry {
    pub commands: Vec<Box<dyn GnosisCommand>>,
}
