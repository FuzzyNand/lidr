
pub mod service;
pub use clap::{Parser, Subcommand, Args, ValueEnum, Arg, CommandFactory, FromArgMatches};
pub use clap::Command;
pub use clap::ArgMatches;
pub use service::{CompletionGenerator, ShellType};
