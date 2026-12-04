use crate::{
    error::{Error, Result},
    launch::ZenCmd,
    profiles::find,
};

use clap::{Parser, Subcommand};
use std::{
    io,
    path::PathBuf,
    process::{ExitCode, Stdio},
};

mod cmd;
mod error;
mod launch;
mod platform;
mod profiles;

const ZEN_CMD: &str = "ZEN_CMD";
const ZEN_PROFILES_DIR: &str = "ZEN_PROFILES_DIR";

/// Opening and switching between Zen instances
#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(after_help = env_help())]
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

fn env_help() -> String {
    let styles = clap::builder::Styles::default();
    let h = styles.get_header();
    let l = styles.get_literal();
    format!(
        "\
{h}Environment variables:{h:#}
  {l}{ZEN_CMD}{l:#}           Command that launches Zen, e.g. \"flatpak run app.zen_browser.zen\"
  {l}{ZEN_PROFILES_DIR}{l:#}  Directory containing Zen's profiles.ini

Set both to skip install detection; setting only one is an error."
    )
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
    std::env::var_os(ZEN_CMD)
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.to_str()
                .ok_or_else(|| Error::InvalidZenCmd("not valid UTF-8".into()))
                .and_then(ZenCmd::try_from)
        })
        .transpose()
}

fn get_profiles_dir() -> Option<PathBuf> {
    std::env::var_os(ZEN_PROFILES_DIR)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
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
                        if let Err(e) = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
                            return Err(match e.kind() {
                                io::ErrorKind::NotFound => Error::CommandNotFound(z.cmd.program),
                                _ => Error::LaunchFailed(e.to_string()),
                            });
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
