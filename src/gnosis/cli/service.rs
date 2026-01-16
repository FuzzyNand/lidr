use clap::Command;
use clap_complete::{generate, Shell}; 
use std::io;


pub struct CompletionGenerator;

impl CompletionGenerator {
    
    pub fn generate(shell: Shell, cmd: &mut Command, bin_name: &str) {
        generate(shell, cmd, bin_name, &mut io::stdout());
    }
}


pub use clap_complete::Shell as ShellType;
