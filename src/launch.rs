use std::{ffi::OsString, process::Command};

use crate::error::Error;
use crate::profiles::Profile;
use crate::url::Url;

#[derive(Debug, Clone, PartialEq)]
pub struct ZenCmd {
    pub program: OsString,
    pub args: Vec<OsString>,
}

impl TryFrom<&str> for ZenCmd {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match shlex::split(s).as_deref() {
            None => Err(Error::InvalidZenCmd(format!("invalid string: {s:?}"))),
            Some([]) => Err(Error::InvalidZenCmd("empty command".into())),
            Some([program, args @ ..]) => Ok(ZenCmd {
                program: program.into(),
                args: args.iter().map(Into::into).collect(),
            }),
        }
    }
}

impl From<&ZenCmd> for Command {
    fn from(z: &ZenCmd) -> Self {
        let mut cmd = Command::new(&z.program);
        cmd.args(&z.args);
        cmd
    }
}

pub fn build_argv(zen: &ZenCmd, profile: &Profile, urls: &[Url]) -> Command {
    let mut cmd: Command = zen.into();
    cmd.arg("-P");
    cmd.arg(&profile.name);
    cmd.args(urls);
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // a non-empty prefix, so the tests check it comes before `-P`
    fn zen_cmd() -> ZenCmd {
        ZenCmd {
            program: "flatpak".into(),
            args: vec!["run".into(), "app.zen_browser.zen".into()],
        }
    }

    #[test]
    fn build_argv_with_urls() {
        let profile = Profile {
            name: "P2".to_string(),
            path: PathBuf::from("/zen/Profiles/abcd1234.P2"),
        };
        let urls: Vec<Url> = vec![
            "https://a.com".parse().unwrap(),
            "https://b.com".parse().unwrap(),
        ];

        let cmd = build_argv(&zen_cmd(), &profile, &urls);

        assert_eq!(cmd.get_program(), "flatpak");
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(
            args,
            [
                "run",
                "app.zen_browser.zen",
                "-P",
                "P2",
                "https://a.com",
                "https://b.com",
            ]
        );
    }

    #[test]
    fn build_argv_without_urls() {
        let profile = Profile {
            name: "P2".to_string(),
            path: PathBuf::from("/zen/Profiles/abcd1234.P2"),
        };

        let cmd = build_argv(&zen_cmd(), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args, ["run", "app.zen_browser.zen", "-P", "P2"]);
    }

    #[test]
    fn build_argv_profile_name_with_spaces_is_one_arg() {
        let profile = Profile {
            name: "Default (release)".to_string(),
            path: PathBuf::from("/zen/Profiles/wxyz5678.Default (release)"),
        };

        let cmd = build_argv(&zen_cmd(), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args.last().unwrap(), &"Default (release)");
        assert_eq!(args.len(), 4);
    }
}
