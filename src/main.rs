use crate::{
    error::{Error, Result},
    launch::ZenCmd,
    profiles::find,
};

use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

mod cmd;
mod error;
mod launch;
mod platform;
mod profiles;

/// Opening and switching between Zen instances
#[derive(Parser)]
#[command(version, about, long_about = None)]
// todo: mention env-vars
struct Args {
    /// Profile name
    name: Option<String>, // ! this can't be required!

    /// URLs to open (optional)
    url: Vec<String>,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Print the actions and argv that would run, without running them
    #[arg(long)]
    dry_run: bool,

    /// Print diagnostics to stderr
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// lists available profiles
    List {
        /// formats output as json
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("zen-open: {e}");
            ExitCode::from(e.exit_code())
        }
    }
}

fn get_zen_cmd() -> Result<Option<ZenCmd>> {
    std::env::var_os("ZEN_CMD")
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.to_str()
                .ok_or_else(|| Error::InvalidZenCmd("not valid UTF-8".into()))
                .and_then(ZenCmd::try_from)
        })
        .transpose()
}

fn get_profiles_dir() -> Option<PathBuf> {
    std::env::var_os("ZEN_PROFILES_DIR")
        .filter(|s| !s.is_empty())
        .map(|s| PathBuf::from(s))
}

fn run() -> Result<()> {
    let args = Args::parse();

    let cmd = get_zen_cmd()?;
    let dir = get_profiles_dir();

    let z = platform::resolve(cmd, dir)?;

    match args.command {
        Some(Commands::List { json }) => cmd::list::run(&z.profiles_dir, json),
        None => {
            match &args.name {
                Some(name) => {
                    let p = profiles::load(&z.profiles_dir).and_then(|(ps, _)| find(name, ps))?;

                    let mut cmd = launch::build_argv(&z.cmd, &p, &args.url);

                    if args.dry_run {
                        let line = std::iter::once(cmd.get_program())
                            .chain(cmd.get_args())
                            .map(|s| format!("{s:?}"))
                            .collect::<Vec<_>>()
                            .join(" ");
                        eprintln!("{line}");
                    } else {
                        let out = cmd.output()?;
                        if !out.status.success() {
                            return Err(Error::LaunchFailed(
                                String::from_utf8_lossy(&out.stderr).trim().to_string(),
                            ));
                        }

                        if args.verbose {
                            match args.url.as_slice() {
                                [] => eprintln!("Opening {}", p.name),
                                [url] => eprintln!("Opening {url} in {}", p.name),
                                urls => eprintln!("Opening {} URLs in {}", urls.len(), p.name),
                            }
                        }
                    }
                }
                // todo: fall back to the default profile when none is given
                None => return Err(Error::NoProfile),
            }
            Ok(())
        }
    }
}
