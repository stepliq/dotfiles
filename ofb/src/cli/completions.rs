use anyhow::{bail, Result};
use clap_complete::{generate, Shell};
use std::fs;
use std::io;
use std::path::PathBuf;

pub fn print(shell: Shell) {
    let mut cmd = super::command();
    generate(shell, &mut cmd, "ofb", &mut io::stdout());
}

pub fn install(shell: Shell) -> Result<()> {
    let home = home_dir()?;
    let path = match shell {
        Shell::Zsh => {
            let dir = home.join(".local/share/zsh/site-functions");
            fs::create_dir_all(&dir)?;
            dir.join("_ofb")
        }
        Shell::Bash => {
            let dir = home.join(".local/share/bash-completion/completions");
            fs::create_dir_all(&dir)?;
            dir.join("ofb")
        }
        Shell::Fish => {
            let dir = home.join(".config/fish/completions");
            fs::create_dir_all(&dir)?;
            dir.join("ofb.fish")
        }
        other => {
            bail!("automatic install not wired for {other}; use: ofb completions {other}")
        }
    };

    let mut cmd = super::command();
    let mut buf = Vec::new();
    generate(shell, &mut cmd, "ofb", &mut buf);
    fs::write(&path, buf)?;
    println!("wrote {}", path.display());
    if matches!(shell, Shell::Zsh) {
        invalidate_zcompdump(&home)?;
        println!("cleared ~/.zcompdump* so the next shell picks up completions");
        println!("restart the shell (or run: rm -f ~/.zcompdump*; exec zsh)");
    }
    Ok(())
}

fn invalidate_zcompdump(home: &std::path::Path) -> Result<()> {
    for entry in fs::read_dir(home).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name == ".zcompdump" || name.starts_with(".zcompdump.") {
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(())
}

fn home_dir() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("HOME is not set"))
}
