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
mod profiles;

/// Opening and switching between Zen instances
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Profile name
    name: Option<String>, // ! this can't be required!

    /// URLs to open (optional)
    url: Vec<String>,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Path to the Zen application bundle
    #[arg(long, global = true, value_name = "PATH", env = "ZEN_APP")]
    app: Option<String>,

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

pub struct App {
    pub app: PathBuf,
    pub zen: ZenCmd,
    pub profiles_dir: PathBuf,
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

fn build_app_config(
    maybe_app_path: Option<String>,
    maybe_profiles_dir_path: Option<String>,
) -> Result<App> {
    let app = match maybe_app_path {
        Some(s) => PathBuf::from(s),
        // todo: make this OS agnostict
        None => PathBuf::from("/Applications/Zen.app"),
    };

    let profiles_dir = match maybe_profiles_dir_path {
        Some(s) => PathBuf::from(s),
        // macOS: ~/Library/Application Support/zen
        None => dirs::data_dir().ok_or(Error::NoDataDir)?.join("zen"),
    };

    let zen = ZenCmd {
        program: "open".into(),
        args: vec!["-n".into(), "-a".into(), (&app).into(), "--args".into()],
    };

    Ok(App {
        app,
        zen,
        profiles_dir,
    })
}

fn run() -> Result<()> {
    let args = Args::parse();

    // - [ ] figure out OS
    // - [ ] build corresponding command
    let app = build_app_config(args.app, args.profiles_dir)?;

    match args.command {
        Some(Commands::List { json }) => {
            cmd::list::run(app, json)?;
            Ok(())
        }
        None => {
            ensure_app_exists(&app)?;

            match &args.name {
                Some(name) => {
                    let (ps, _) = profiles::load(&app.profiles_dir)?;
                    let p = find(name, &ps)?;

                    let mut cmd = launch::build_argv(&app.zen, p, &args.url);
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

fn ensure_app_exists(app: &App) -> Result<()> {
    if !app.app.is_dir() {
        return Err(Error::ZenNotFound(app.app.to_owned()));
    }
    Ok(())
}
