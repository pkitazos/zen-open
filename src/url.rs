use std::{ffi::OsStr, str::FromStr};

#[derive(Debug, Clone)]
pub struct Url(String);

impl AsRef<OsStr> for Url {
    fn as_ref(&self) -> &OsStr {
        self.0.as_ref()
    }
}

impl std::fmt::Display for Url {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Url {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(':') {
            Some((scheme, _)) if is_valid_scheme(scheme) => Ok(Url(s.to_owned())),
            _ => Err(format!("not a URL (to open a profile, use -p {s})")),
        }
    }
}

fn is_valid_scheme(v: &str) -> bool {
    let mut bytes = v.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_urls() {
        for input in [
            "https://a.com",
            "http://localhost:8080",
            "about:blank",
            "file:///tmp/test.html",
            "mailto:user@example.com",
            "view-source:https://a.com",
            "git+https://example.com/repo.git",
            "com.example.app:callback",
        ] {
            let url = input.parse::<Url>().unwrap();
            assert_eq!(url.as_ref(), input);
        }
    }

    #[test]
    fn invalid_urls() {
        for input in [
            "Main",
            "example.com",
            "123:foo",
            ":foo",
            "+http://a.com",
            "",
        ] {
            assert!(input.parse::<Url>().is_err())
        }
    }
}
