//! xetal-gfx: the native command line of X_eTaL-graphics.

use std::process::ExitCode;

use clap::Parser;
use graphics_core::Platform;
use graphics_native::cli::{Cli, Command};
use graphics_native::report;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Backends { all: true } => print!("{}", report::backends_all()),
        Command::Backends { all: false } => {
            let platform = Platform::current();
            print!("{}", report::backends_on(platform, cli.backend));
            if let Err(e) = platform.resolve(cli.backend) {
                eprintln!("xetal-gfx: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::SUCCESS
}
