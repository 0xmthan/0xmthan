mod draw;
mod fonts;
mod github;
mod summary;
mod svg;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs, io, process};

use summary::Summary;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Reads an environment variable, treating an empty value as unset.
fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

/// Only touches `path` when the bytes differ, so an unchanged graphic never
/// produces an empty commit.
fn write(path: &Path, svg: &str) -> io::Result<bool> {
    if fs::read(path).is_ok_and(|old| old == svg.as_bytes()) {
        return Ok(false);
    }
    fs::write(path, svg)?;
    Ok(true)
}

fn run() -> Result<()> {
    let token = var("GITHUB_TOKEN").ok_or("GITHUB_TOKEN is not set")?;
    let login = var("GH_LOGIN").unwrap_or_else(|| "0xmthan".into());
    let out_dir = PathBuf::from(var("OUT_DIR").unwrap_or_else(|| "assets".into()));

    let s = Summary::new(github::fetch(&login, &token)?);
    fs::create_dir_all(&out_dir)?;

    let mut files = vec![
        ("stats.svg".to_string(), draw::stats(&s)),
        ("about.svg".to_string(), draw::about(&login)),
        ("social.svg".to_string(), draw::social(&s)),
        ("streak.svg".to_string(), draw::streak(&s)),
        ("langs.svg".to_string(), draw::langs(&s)),
        ("weekday.svg".to_string(), draw::weekday(&s)),
        ("year.svg".to_string(), draw::year(&s)),
        ("repos.svg".to_string(), draw::repos(&s)),
        ("activity.svg".to_string(), draw::activity(&s)),
    ];
    for word in ["about", "projects", "social", "activity", "stats"] {
        files.push((format!("hd-{word}.svg"), draw::heading(word)));
    }
    files.sort();

    let mut changed = Vec::new();
    for (name, svg) in &files {
        if write(&out_dir.join(name), svg)? {
            changed.push(name.as_str());
        }
    }

    println!(
        "{} contributions, {} active days, best week {}",
        s.total, s.active, s.best_week
    );
    if changed.is_empty() {
        println!("updated: nothing");
    } else {
        println!("updated: {}", changed.join(", "));
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        process::exit(1);
    }
}
