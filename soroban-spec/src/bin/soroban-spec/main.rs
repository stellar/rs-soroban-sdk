use clap::Error;
use soroban_spec::cli;
use std::env;

fn main() {
    if let Err(e) = cli::run(env::args_os()) {
        match e {
            cli::Error::Clap(e) => e.exit(),
            cli::Error::Shake(_) => {
                Error::raw(clap::error::ErrorKind::ValueValidation, format!("{e}\n")).exit()
            }
        }
    }
}
