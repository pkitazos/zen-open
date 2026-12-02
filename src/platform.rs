use std::path::PathBuf;

#[cfg(target_os = "linux")]
use std::{
    path::Path,
    process::{Command, Stdio},
};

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
            if which::which(&cmd.program).is_err() {
                return Err(Error::CommandNotFound(cmd.program));
            }

            let ini_path = profiles_dir.join("profiles.ini");
            if !ini_path.is_file() {
                return Err(Error::IniNotFound(ini_path));
            }

            Ok(Install { cmd, profiles_dir })
        }

        (Some(_), None) => Err(Error::PartialOverride {
            missing: "ZEN_PROFILES_DIR",
        }),

        (None, Some(_)) => Err(Error::PartialOverride { missing: "ZEN_CMD" }),

        (None, None) => get_os_specific_install(),
    }
}

#[cfg(target_os = "macos")]
fn get_os_specific_install() -> Result<Install> {
    let Some(bin_path) = [
        PathBuf::from("/Applications/Zen.app"),
        dirs::home_dir()
            .ok_or(Error::NoDataDir)?
            .join("Applications/Zen.app"),
    ]
    .into_iter()
    .find(|p| p.is_dir()) else {
        return Err(Error::NoInstallFound); // ! not installed natively
    };

    let profiles_dir = dirs::data_dir().ok_or(Error::NoDataDir)?.join("zen");

    if !profiles_dir.join("profiles.ini").is_file() {
        return Err(Error::NoInstallFound);
    }

    let cmd = ZenCmd {
        program: "open".into(),
        args: Vec::from(["-n".into(), "-a".into(), bin_path.into(), "--args".into()]),
    };

    Ok(Install { cmd, profiles_dir })
}

#[cfg(target_os = "linux")]
fn get_os_specific_install() -> Result<Install> {
    let home = dirs::home_dir().ok_or(Error::NoDataDir)?;

    native_check(&home)
        .or_else(|| flatpak_check(&home))
        .ok_or(Error::NoInstallFound)
}

#[cfg(target_os = "linux")]
fn native_check(home: &Path) -> Option<Install> {
    let cmd_program_str = ["zen", "zen-browser", "zen-bin"]
        .into_iter()
        .find(|s| which::which(s).is_ok())?; // ! not installed natively

    let profiles_dir = [home.join(".zen"), home.join(".config/zen")]
        .into_iter()
        .find(|p| p.join("profiles.ini").is_file())?; // ! binary exists, but profiles.ini is missing

    Some(Install {
        cmd: ZenCmd {
            program: cmd_program_str.into(),
            args: Vec::new(),
        },
        profiles_dir,
    })
}

#[cfg(target_os = "linux")]
fn flatpak_check(home: &Path) -> Option<Install> {
    let installed = Command::new("flatpak")
        .args(["info", "app.zen_browser.zen"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());

    if !installed {
        return None; // ! Zen flatpak not installed
    }

    let profiles_dir = home.join(".var/app/app.zen_browser.zen/.zen");
    if !profiles_dir.join("profiles.ini").is_file() {
        return None; // ! flatpak Zen exists, but profiles.ini is missing
    }

    Some(Install {
        cmd: ZenCmd {
            program: "flatpak".into(),
            args: Vec::from(["run".into(), "app.zen_browser.zen".into()]),
        },
        profiles_dir,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("zen-open supports macOS and Linux only");
