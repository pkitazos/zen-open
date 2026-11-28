use std::path::Path;

use crate::error::Result;
use crate::profiles::{self, Profile, ProfileView};

pub fn run(profiles_dir: &Path, json: bool) -> Result<()> {
    let (profiles, default_idx) = profiles::load(profiles_dir)?;
    let ps: Vec<_> = profiles.iter().enumerate().collect();

    if json {
        let json = format_json(ps, default_idx)?;
        println!("{json}");
    } else {
        let out = format_list(ps, default_idx);
        println!("{out}");
    }
    Ok(())
}

fn format_json(ps: Vec<(usize, &Profile)>, default_idx: Option<usize>) -> Result<String> {
    let out: Vec<_> = ps
        .into_iter()
        .map(|(i, p)| ProfileView {
            name: &p.name,
            path: &p.path,
            default: (Some(i) == default_idx).then_some(true),
        })
        .collect();

    let json = serde_json::to_string_pretty(&out)?;
    Ok(json)
}

fn format_list(ps: Vec<(usize, &Profile)>, default_idx: Option<usize>) -> String {
    ps.into_iter()
        .map(|(i, p)| {
            if default_idx.is_some_and(|idx| idx == i) {
                // figure out how to actually mark "default" and "currently running" distinctly
                format!("* {}", p.name)
            } else {
                format!("  {}", p.name)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
