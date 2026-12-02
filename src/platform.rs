use std::path::PathBuf;

#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};

use crate::{
    error::{Error, Result},
    launch::ZenCmd,
};

pub struct Install {
    pub cmd: ZenCmd,
    pub profiles_dir: PathBuf,
}

pub fn resolve(cmd: Option<ZenCmd>, dir: Option<PathBuf>) -> Result<Install> {
    match (cmd, dir) {
        (Some(cmd), Some(profiles_dir)) => {
            if let Err(e) = which::which(&cmd.program) {
                // todo: fix error variant
                return Err(Error::InvalidZenCmd(format!("{e:?}, no command bro")));
            }

            if !profiles_dir.join("profiles.ini").is_file() {
                // todo: fix error variant
                return Err(Error::InvalidZenCmd(
                    "no profiles dir or broken or something".into(),
                ));
            }

            Ok(Install { cmd, profiles_dir })
        }

        (None, None) => get_os_specific_install(),

        // todo: fix error variant
        (_, _) => Err(Error::InvalidZenCmd(
            "both must be set together".to_string(),
        )),
    }
}

#[cfg(target_os = "macos")]
fn get_os_specific_install() -> Result<Install> {
    let bin_path = PathBuf::from("/Applications/Zen.app");
    if !bin_path.exists() {
        // todo: fix error variant
        return Err(Error::ZenNotFound(bin_path));
    }

    let profiles_dir = dirs::data_dir().ok_or(Error::NoDataDir)?.join("zen");

    if !profiles_dir.join("profiles.ini").is_file() {
        // todo: fix error variant
        return Err(Error::InvalidZenCmd(
            "no profiles dir or broken or something".into(),
        ));
    }

    let cmd = ZenCmd {
        program: "open".into(),
        args: vec![
            "-n".into(),
            "-a".into(),
            "/Applications/Zen.app".into(),
            "--args".into(),
        ],
    };

    Ok(Install { cmd, profiles_dir })
}

// todo: fix all the error variants below, they're all wrong but I'm lazy

#[cfg(target_os = "linux")]
fn get_os_specific_install() -> Result<Install> {
    let home = dirs::home_dir().ok_or(Error::NoDataDir)?;

    if let Some(install) = native_check(&home)? {
        return Ok(install);
    }

    if let Some(install) = flatpak_check(&home)? {
        return Ok(install);
    }

    Err(Error::ZenNotFound)
}

#[cfg(target_os = "linux")]
fn native_check(home: &Path) -> Result<Option<Install>> {
    let Some(cmd_program_str) = ["zen", "zen-browser", "zen-bin"]
        .into_iter()
        .find(|s| which::which(s).is_ok())
    else {
        return Ok(None); // ! not installed natively
    };

    let profiles_dir = [home.join(".zen"), home.join(".config/zen")]
        .into_iter()
        .find(|p| p.join("profiles.ini").is_file())
        .ok_or(Error::NoDataDir)?; // error: binary exists, but profiles.ini is missing

    Ok(Some(Install {
        cmd: ZenCmd {
            program: cmd_program_str.into(),
            args: Vec::new(),
        },
        profiles_dir,
    }))
}

#[cfg(target_os = "linux")]
fn flatpak_check(home: &Path) -> Result<Option<Install>> {
    let installed = Command::new("flatpak")
        .args(["info", "app.zen_browser.zen"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());

    if !installed {
        return Ok(None); // ! Zen flatpak not installed
    }

    let profiles_dir = home.join(".var/app/app.zen_browser.zen/.zen");
    if !profiles_dir.join("profiles.ini").is_file() {
        return Err(Error::NoDataDir); // error: flatpak Zen exists, but profiles.ini is missing
    }

    Ok(Some(Install {
        cmd: ZenCmd {
            program: "flatpak".into(),
            args: Vec::from(["run".into(), "app.zen_browser.zen".into()]),
        },
        profiles_dir,
    }))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("zen-open supports macOS and Linux only");
