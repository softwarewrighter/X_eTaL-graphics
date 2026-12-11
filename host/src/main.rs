//! `xetal-xg`: X_eTaL-extensions' bridge host, `xetal-x`, with the
//! graphics package linked in, so a program's graphics windows are
//! served on the main thread (docs/plan.md P12). Everything else is
//! xetal-x's: the vendored X_eTaL CLI (`xetal-command`, at
//! XETAL_COMMIT), its store wrapped so `ext:` paths reach native
//! extensions, `--ext DIR` and `XETAL_EXT_PATH` for more packages,
//! `--ext-list`. This main and `cli.rs` follow xetal-x's
//! (crates/xetal-x/src/main.rs at EXTENSIONS_COMMIT), split up.
//!
//! The graphics package (extension/ here) is always loaded; other
//! packages load as shared libraries, as in xetal-x.

mod cli;
mod ext;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use xetal_command::Host;
use xetal_ext_loader::Registry;

fn main() -> ExitCode {
    sigpipe::reset();
    let (argv, registry) = match start() {
        Ok(Some(started)) => started,
        Ok(None) => return ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    // From here on, the vendored CLI's main, as xetal-x runs it.
    xetal_tty::install(Arc::new(xetal_line::Terminal));
    let argv = argv.into_iter().map(|a| a.to_string_lossy().into_owned());
    let cli = xetal_command::parse(argv).unwrap_or_else(|e| e.exit());
    xetal_grid::set_ascii(cli.ascii);
    xetal_grid::set_boxed(cli.boxed);
    xetal_system::set_flags(cli.cfg.clone());
    let command = cli::command(cli.command, cli.script, cli.script_args);
    cli::install_store(cli.draw, cli.events, &command, registry);
    // The program runs on a thread of its own; this (the main) thread
    // serves its windows, and does nothing unless it opens one.
    let done = Arc::new(AtomicBool::new(false));
    let finished = done.clone();
    let program = std::thread::spawn(move || {
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        let mut host = Host {
            files: &xetal_command::Local,
            out: &mut out,
            err: &mut err,
            seed: None,
        };
        let result = cli::run(&command, &mut host).map_err(|d| cli::placed(d, &command, &host));
        finished.store(true, Ordering::SeqCst);
        result
    });
    xetal_ext_ui::serve(|| done.load(Ordering::SeqCst));
    finish(program.join())
}

/// The arguments for the vendored CLI and the loaded extensions; None
/// when `--ext-list` has listed them; an error to print.
fn start() -> Result<Option<(Vec<std::ffi::OsString>, Registry)>, String> {
    let (argv, ext_dirs, list) =
        ext::split_args(std::env::args_os()).map_err(|m| format!("error[ext]: {m}"))?;
    let (registry, facades) = ext::load(&ext_dirs).map_err(|d| d.to_string())?;
    if let Some(path) = ext::library_path(&facades) {
        // SAFETY: no other thread exists yet; the vendored CLI reads
        // XETAL_PATH when a program imports a library.
        unsafe { std::env::set_var("XETAL_PATH", path) };
    }
    if list {
        print!("{}", ext::listing(&registry));
        return Ok(None);
    }
    if argv.get(1).is_some_and(|a| a == "--version" || a == "-V") {
        println!(
            "xetal-xg {} (X_eTaL-graphics, with X_eTaL-extensions {}): xetal-x with graphics linked in",
            env!("CARGO_PKG_VERSION"),
            include_str!("../../EXTENSIONS_COMMIT")
                .trim()
                .get(..8)
                .unwrap_or("unknown"),
        );
    }
    Ok(Some((argv, registry)))
}

/// The program's result: its text printed, or its error.
fn finish(joined: std::thread::Result<Result<String, xetal_base::Diagnostic>>) -> ExitCode {
    match joined {
        Ok(Ok(text)) => {
            if !text.is_empty() {
                println!("{text}");
            }
            ExitCode::SUCCESS
        }
        Ok(Err(diag)) => {
            eprintln!("{diag}");
            ExitCode::FAILURE
        }
        Err(_) => {
            eprintln!("error[internal]: the program's thread failed");
            ExitCode::FAILURE
        }
    }
}
