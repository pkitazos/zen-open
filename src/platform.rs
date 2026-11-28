use std::path::PathBuf;

use crate::{
    error::{Error, Result},
    launch::ZenCmd,
};

#[cfg(target_os = "macos")]
pub fn default_zen_cmd() -> Result<ZenCmd> {
    Ok(ZenCmd {
        program: "open".into(),
        args: vec![
            "-n".into(),
            "-a".into(),
            "/Applications/Zen.app".into(),
            "--args".into(),
        ],
    })
}

#[cfg(target_os = "macos")]
pub fn default_profiles_dir() -> Result<PathBuf> {
    Ok(dirs::data_dir().ok_or(Error::NoDataDir)?.join("zen"))
}

#[cfg(target_os = "linux")]
pub fn default_zen_cmd() -> Result<ZenCmd> {
    Ok(ZenCmd {
        program: "flatpak".into(),
        args: vec!["run".into(), "app.zen_browser.zen".into()],
    })
}

#[cfg(target_os = "linux")]
pub fn default_profiles_dir() -> Result<PathBuf> {
    Ok(dirs::home_dir()
        .ok_or(Error::NoDataDir)? // todo: update error variant
        .join(".var/app/app.zen_browser.zen/.zen"))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("zen-open supports macOS and Linux only");
