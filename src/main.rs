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
// todo: mention env-var only
struct Args {
    /// Profile name
    name: Option<String>, // ! this can't be required!

    /// URLs to open (optional)
    url: Vec<String>,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to the folder containing profiles.ini
    #[arg(long, global = true, value_name = "PATH", env = "ZEN_PROFILES_DIR")]
    profiles_dir: Option<String>,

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

fn resolve_zen_cmd() -> Result<ZenCmd> {
    match std::env::var_os("ZEN_CMD").filter(|s| !s.is_empty()) {
        Some(s) => {
            let s = s
                .to_str()
                .ok_or_else(|| Error::InvalidZenCmd("not valid UTF-8".into()))?;
            ZenCmd::parse(s)
        }
        None => platform::default_zen_cmd(),
    }
}

fn run() -> Result<()> {
    let args = Args::parse();

    let profiles_dir = match &args.profiles_dir {
        Some(s) => PathBuf::from(s),
        None => platform::default_profiles_dir()?,
    };

    match args.command {
        Some(Commands::List { json }) => {
            cmd::list::run(&profiles_dir, json)?;
            Ok(())
        }
        None => {
            match &args.name {
                Some(name) => {
                    let (ps, _) = profiles::load(&profiles_dir)?;
                    let p = find(name, &ps)?;

                    let zen = resolve_zen_cmd()?;
                    let mut cmd = launch::build_argv(&zen, p, &args.url);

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
