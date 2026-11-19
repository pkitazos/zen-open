use std::{ffi::OsString, path::Path, process::Command};

use crate::profiles::Profile;

pub fn build_argv(app_path: &Path, profile: &Profile, urls: &[String]) -> Command {
    let mut cmd = Command::new("open");
    cmd.arg("-n");
    cmd.arg("-a");
    cmd.arg(app_path);
    cmd.arg("--args");
    cmd.arg("-P");
    cmd.arg(&profile.name);
    cmd.args(urls);
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn build_argv_with_urls() {
        let profile = Profile {
            name: "P2".to_string(),
            path: PathBuf::from("/zen/Profiles/abcd1234.P2"),
        };
        let urls = vec!["https://a.com".to_string(), "https://b.com".to_string()];

        let cmd = build_argv(Path::new("/Applications/Zen.app"), &profile, &urls);

        assert_eq!(cmd.get_program(), "open");
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(
            args,
            [
                "-n",
                "-a",
                "/Applications/Zen.app",
                "--args",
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

        let cmd = build_argv(Path::new("/Applications/Zen.app"), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(
            args,
            ["-n", "-a", "/Applications/Zen.app", "--args", "-P", "P2"]
        );
    }

    #[test]
    fn build_argv_profile_name_with_spaces_is_one_arg() {
        let profile = Profile {
            name: "Default (release)".to_string(),
            path: PathBuf::from("/zen/Profiles/wxyz5678.Default (release)"),
        };

        let cmd = build_argv(Path::new("/Applications/Zen.app"), &profile, &[]);

        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args.last().unwrap(), &"Default (release)");
        assert_eq!(args.len(), 6);
    }
}
