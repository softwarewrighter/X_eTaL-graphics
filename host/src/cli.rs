//! The vendored CLI's pieces that xetal-x repeats around
//! `xetal_command` (crates/xetal-x/src/main.rs at EXTENSIONS_COMMIT,
//! copied unchanged but for layout): the interactive commands, the
//! editor's screen, placing a diagnostic, the command for a bare
//! script, and the store with `ext:` paths sent to the extensions.

use xetal_base::Diagnostic;
use xetal_command::{Cli, Command, Host};

/// The interactive commands on this terminal; the rest through the
/// library.
pub fn run(command: &Command, host: &mut Host) -> Result<String, Diagnostic> {
    match command {
        Command::Repl => {
            xetal_repl::stdio().map_err(|e| Diagnostic::new("io", e.to_string()))?;
            Ok(String::new())
        }
        Command::Edit {
            file,
            screen: true,
            keys,
            size,
        } => screen(file, keys.as_deref().unwrap_or(""), size),
        Command::Edit { file, .. } => {
            use std::io::IsTerminal;
            if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
                return Err(Diagnostic::new(
                    "no-terminal",
                    "xetal edit needs a terminal",
                ));
            }
            xetal_edit::run(std::path::Path::new(file))
                .map_err(|e| Diagnostic::new("io", e.to_string()))?;
            Ok(String::new())
        }
        _ => xetal_command::run(command, host),
    }
}

/// `xetal edit FILE --screen --keys KEYS --size COLSxROWS`: the
/// editor's screen after the keys, as text.
fn screen(file: &str, keys: &str, size: &str) -> Result<String, Diagnostic> {
    let bad = |m: String| Diagnostic::new("bad-screen", m);
    let size = size
        .split_once('x')
        .and_then(|(c, r)| Some((c.parse::<u16>().ok()?, r.parse::<u16>().ok()?)))
        .filter(|(c, r)| *c > 0 && *r > 0)
        .ok_or_else(|| bad(format!("--size must be COLSxROWS, as 100x32, got {size:?}")))?;
    let keys = xetal_keys::keys(keys).map_err(bad)?;
    let editor = xetal_edit::Editor::open(std::path::Path::new(file))
        .map_err(|e| Diagnostic::new("io", format!("cannot read {file}: {e}")))?;
    Ok(xetal_shell::screen(editor, &keys, size).join("\n"))
}

/// `d` with its file, line and column, if it has a span not yet placed.
pub fn placed(d: Diagnostic, command: &Command, host: &Host) -> Diagnostic {
    match (d.place(), d.span, command.source(host)) {
        (None, Some(_), Some(Ok(text))) => d.placed_in(&command.origin(), &text),
        _ => d,
    }
}

/// The command to run: a subcommand, or `run` for a bare script.
pub fn command(command: Option<Command>, script: Option<String>) -> Command {
    use clap::CommandFactory;
    match (command, script) {
        (Some(_), Some(script)) => Cli::command()
            .error(
                clap::error::ErrorKind::ArgumentConflict,
                format!("give a subcommand or a script, not both ({script})"),
            )
            .exit(),
        (Some(command), None) => command,
        (None, Some(file)) => Command::Run {
            file,
            untyped: false,
            seed: None,
            echo: false,
            delay: None,
            context: None,
        },
        (None, None) => Cli::command()
            .error(
                clap::error::ErrorKind::MissingSubcommand,
                "give a subcommand or a script FILE",
            )
            .exit(),
    }
}

/// The vendored CLI's drawing store (pictures as numbered SVG files),
/// wrapped so `ext:` paths reach the extensions.
pub fn install_store(
    draw: Option<String>,
    events: Option<String>,
    command: &Command,
    registry: xetal_ext_loader::Registry,
) {
    let dir = draw
        .or_else(|| std::env::var("XETAL_DRAW").ok())
        .unwrap_or_else(|| ".".into());
    let file = match command {
        Command::Run { file, .. } => Some(file.as_str()),
        Command::Eval(args) => args.input.file.as_deref(),
        _ => None,
    };
    let stem = file
        .and_then(|f| std::path::Path::new(f).file_stem())
        .map_or_else(
            || command.stage().to_string(),
            |s| s.to_string_lossy().into_owned(),
        );
    let notify = |path: &std::path::Path| eprintln!("drawn {}", path.display());
    let inner = xetal_store::Drawing::new(dir, &stem, notify);
    // --events FILE: scripted events for the program (as the CLI does)
    let inner = match events.map(std::fs::read_to_string) {
        Some(Ok(lines)) => inner.scripted(&lines),
        Some(Err(e)) => {
            eprintln!("error[io]: --events: {e}");
            std::process::exit(2);
        }
        None => inner,
    };
    xetal_store::install(std::sync::Arc::new(xetal_ext_bridge::ExtStore::new(
        inner, registry,
    )));
}
