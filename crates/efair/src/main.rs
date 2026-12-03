use std::path::PathBuf;
use std::process::{Command as Process, ExitCode};
use std::{env, io};

use clap::{Parser, Subcommand};

/// EFAIR: Environment-First API Invoker.
#[derive(Parser)]
#[command(name = "efair", version, about, arg_required_else_help = true)]
struct Cli {
    /// Launch the graphical interface (same as `efair gui`)
    #[arg(short = 'g', long = "gui", global = true)]
    gui: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Launch the graphical interface (efair-gui)
    Gui,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.gui || matches!(cli.command, Some(Command::Gui)) {
        return match launch_gui() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("error: could not launch {GUI_BIN}: {err}");
                ExitCode::FAILURE
            }
        };
    }

    eprintln!("{}: not implemented yet", efair_core::NAME);
    ExitCode::FAILURE
}

const GUI_BIN: &str = if cfg!(windows) { "efair-gui.exe" } else { "efair-gui" };

/// Spawns `efair-gui` located next to the current executable, without waiting for it.
fn launch_gui() -> io::Result<()> {
    let mut path: PathBuf = env::current_exe()?;
    path.set_file_name(GUI_BIN);
    Process::new(path).spawn().map(drop)
}
