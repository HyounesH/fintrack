use crate::{CliResult, command_prelude::*};
use clap::{ArgMatches, Command};

pub type Excec = fn(&mut GlobalContext, &ArgMatches) -> CliResult;

pub fn cli() -> Vec<Command> {
    vec![
        init::cli(),
        add::cli(),
        list::cli(),
        delete::cli(),
        update::cli(),
        subcategory::cli(),
        total::cli(),
    ]
}

pub fn build_exec(cmd: &str) -> Option<Excec> {
    match cmd {
        "init" => Some(init::exec),
        "add" => Some(add::exec),
        "list" => Some(list::exec),
        "delete" => Some(delete::exec),
        "update" => Some(update::exec),
        "subcategory" => Some(subcategory::exec),
        "total" => Some(total::exec),
        _ => None,
    }
}

pub mod add;
pub mod delete;
pub mod init;
pub mod list;
pub mod subcategory;
pub mod total;
pub mod update;